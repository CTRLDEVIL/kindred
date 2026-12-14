use std::net::{TcpListener, UdpSocket};
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitCode};

use crate::proton::isolation_capture::start_capture;
use crate::proton::isolation_dns::serve;
use crate::proton::isolation_relay::forward_loopback_to_socket;
use crate::proton::{LoopbackForward, NameMap};

const SETUP_FAILED_EXIT: u8 = 125;
const DNS_ADDRESS: &str = "127.0.0.1:53";
const RESOLV_CONF_PATH: &str = "/etc/resolv.conf";
const RESOLV_CONF_TEXT: &str = "nameserver 127.0.0.1\noptions timeout:1 attempts:1\n";
const OUTBOUND_INTERFACE: &str = "kin0";
const OUTBOUND_V4: &str = "10.255.255.2/24";
const OUTBOUND_V4_GATEWAY: &str = "10.255.255.1";
const OUTBOUND_V6: &str = "fd6b:696e:6472::2/64";
const OUTBOUND_V6_GATEWAY: &str = "fd6b:696e:6472::1";
const RESOLVER_SOCKET_DIRS: [&str; 3] = ["/run/systemd/resolve", "/run/nscd", "/run/avahi-daemon"];
const LOG_LABEL: &str = "network isolation";

struct Request {
    uid: String,
    gid: String,
    names: NameMap,
    forwards: Vec<LoopbackForward>,
    program: Vec<String>,
}

/// Runs as root of a fresh user, network and mount namespace: sets up a loopback, a dummy outbound
/// interface read only by an in-process capture and a name-map resolver, then runs the game as the
/// real user in a nested namespace that cannot change them. Any setup failure skips the game.
pub fn run_isolation_helper(args: &[String]) -> ExitCode {
    let resolv_source = std::env::temp_dir().join(format!("kindred-resolv-{}", std::process::id()));
    let result = parse(args).and_then(|request| {
        prepare_namespace(&request.names, &resolv_source)?;
        start_forwards(&request.forwards)?;
        run_game(&request)
    });
    let _ = std::fs::remove_file(&resolv_source);
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            log(&format!("not starting the game: {error}"));
            ExitCode::from(SETUP_FAILED_EXIT)
        }
    }
}

fn parse(args: &[String]) -> Result<Request, String> {
    let mut uid = None;
    let mut gid = None;
    let mut names = NameMap::default();
    let mut forwards = Vec::new();
    let mut rest = args.iter();
    while let Some(flag) = rest.next() {
        let mut value = || rest.next().cloned().ok_or(format!("{flag} needs a value"));
        match flag.as_str() {
            "--uid" => uid = Some(value()?),
            "--gid" => gid = Some(value()?),
            "--names" => names = NameMap::parse(&value()?)?,
            "--forward" => forwards.push(LoopbackForward::parse(&value()?)?),
            "--" => {
                let program: Vec<String> = rest.cloned().collect();
                if program.is_empty() {
                    return Err("no program to run".to_owned());
                }
                return Ok(Request {
                    uid: uid.ok_or("--uid is missing")?,
                    gid: gid.ok_or("--gid is missing")?,
                    names,
                    forwards,
                    program,
                });
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Err("no `--` before the program".to_owned())
}

fn prepare_namespace(names: &NameMap, resolv_source: &Path) -> Result<(), String> {
    run_tool("ip", &["link", "set", "lo", "up"])?;
    run_tool("ip", &["link", "add", OUTBOUND_INTERFACE, "type", "dummy"])?;
    run_tool(
        "ip",
        &["addr", "add", OUTBOUND_V4, "dev", OUTBOUND_INTERFACE],
    )?;
    run_tool(
        "ip",
        &[
            "-6",
            "addr",
            "add",
            OUTBOUND_V6,
            "dev",
            OUTBOUND_INTERFACE,
            "nodad",
        ],
    )?;
    run_tool("ip", &["link", "set", OUTBOUND_INTERFACE, "up"])?;
    run_tool(
        "ip",
        &[
            "route",
            "add",
            "default",
            "via",
            OUTBOUND_V4_GATEWAY,
            "dev",
            OUTBOUND_INTERFACE,
            "onlink",
        ],
    )?;
    run_tool(
        "ip",
        &[
            "-6",
            "route",
            "add",
            "default",
            "via",
            OUTBOUND_V6_GATEWAY,
            "dev",
            OUTBOUND_INTERFACE,
            "onlink",
        ],
    )?;
    start_capture(log).map_err(|error| format!("packet capture: {error}"))?;
    let socket = UdpSocket::bind(DNS_ADDRESS).map_err(|error| format!("resolver: {error}"))?;
    let names = names.clone();
    std::thread::spawn(move || serve(socket, names, log));
    point_resolver_at_loopback(resolv_source)
}

fn start_forwards(forwards: &[LoopbackForward]) -> Result<(), String> {
    for forward in forwards {
        let listener = TcpListener::bind(("127.0.0.1", forward.port))
            .map_err(|error| format!("forward port {}: {error}", forward.port))?;
        forward_loopback_to_socket(listener, forward.socket.clone());
        log(&format!(
            "relaying 127.0.0.1:{} to {}",
            forward.port,
            forward.socket.display()
        ));
    }
    Ok(())
}

fn point_resolver_at_loopback(source: &Path) -> Result<(), String> {
    let resolv_target = std::fs::canonicalize(RESOLV_CONF_PATH).ok();
    let mut written_under_hidden_dir = false;
    for dir in RESOLVER_SOCKET_DIRS {
        if !Path::new(dir).is_dir() {
            continue;
        }
        run_tool("mount", &["-t", "tmpfs", "tmpfs", dir])?;
        if resolv_target
            .as_ref()
            .is_some_and(|target| target.starts_with(dir))
        {
            written_under_hidden_dir = true;
        }
    }
    let Some(target) = resolv_target else {
        log("resolv.conf does not resolve: the game starts without the loopback resolver");
        return Ok(());
    };
    if written_under_hidden_dir {
        return std::fs::write(&target, RESOLV_CONF_TEXT)
            .map_err(|error| format!("resolv.conf: {error}"));
    }
    std::fs::write(source, RESOLV_CONF_TEXT).map_err(|error| format!("resolv.conf: {error}"))?;
    // The source file must outlive the bind mount: a bind of an unlinked file cannot be bound again
    // by the container runtime.
    run_tool(
        "mount",
        &[
            "--bind",
            &source.display().to_string(),
            &target.display().to_string(),
        ],
    )
}

fn run_game(request: &Request) -> Result<u8, String> {
    log(&format!("starting {} with no network", request.program[0]));
    let status = Command::new("unshare")
        .args([
            "--user",
            "--map-user",
            &request.uid,
            "--map-group",
            &request.gid,
            "--",
        ])
        .args(&request.program)
        .status()
        .map_err(|error| format!("cannot start the game: {error}"))?;
    let code = status
        .code()
        .or_else(|| status.signal().map(|signal| 128 + signal))
        .unwrap_or(1);
    Ok(u8::try_from(code).unwrap_or(1))
}

fn run_tool(program: &str, args: &[&str]) -> Result<(), String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|error| format!("{program}: {error}"))?;
    if output.status.success() {
        return Ok(());
    }
    Err(format!(
        "{program} {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr).trim()
    ))
}

fn log(line: &str) {
    eprintln!("[{LOG_LABEL}] {line}");
}

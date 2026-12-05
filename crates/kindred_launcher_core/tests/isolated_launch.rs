use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;

use kindred_launcher_core::profile::{LaunchWrapper, ProtonChoice};
use kindred_launcher_core::proton::{
    NameMap, WrapperContext, answer_query, describe_ipv4_packet, describe_ipv6_packet,
    isolation_fields,
};
use kindred_launcher_core::settings::{
    ISOLATE_NETWORK_SETTING_ID, ISOLATION_NAMES_SETTING_ID, SettingValue, Settings,
};
use kindred_launcher_core::steam::candidate_steam_roots;

use crate::scratch::fresh_dir;

const PROBE_SOURCE: &str = "tests/isolation_probe/probe.rs";
const WINDOWS_TARGET: &str = "x86_64-pc-windows-msvc";
const XWIN_CACHE: &str = ".cache/cargo-xwin/xwin";

fn dns_query(name: &str, record_type: u16) -> Vec<u8> {
    let mut query = vec![0x12, 0x34, 0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in name.split('.') {
        query.push(u8::try_from(label.len()).expect("short label"));
        query.extend_from_slice(label.as_bytes());
    }
    query.push(0);
    query.extend_from_slice(&record_type.to_be_bytes());
    query.extend_from_slice(&1u16.to_be_bytes());
    query
}

#[test]
fn name_map_matches_wildcards_and_exact_names_and_demands_loopback() {
    let map = NameMap::parse("*.demonware.net=127.0.0.2, Example.Test=127.0.0.3").expect("parses");
    assert_eq!(
        map.lookup("ops2-pc-auth.prod.demonware.net."),
        vec!["127.0.0.2".parse::<std::net::IpAddr>().unwrap()]
    );
    assert!(map.lookup("demonware.net").is_empty());
    assert!(map.lookup("notdemonware.net").is_empty());
    assert_eq!(map.lookup("EXAMPLE.test").len(), 1);
    assert!(NameMap::parse("a.test=1.1.1.1").is_err());
    assert!(NameMap::parse("a.test").is_err());
}

#[test]
fn resolver_answers_mapped_names_with_loopback_and_everything_else_nxdomain() {
    let map = NameMap::parse("*.demonware.net=127.0.0.2").expect("parses");
    let (response, line) = answer_query(&dns_query("a.demonware.net", 1), &map).expect("answers");
    assert_eq!(response[3] & 0x0f, 0);
    assert_eq!(&response[response.len() - 4..], &[127, 0, 0, 2]);
    assert_eq!(line, "dns A a.demonware.net -> 127.0.0.2");
    let (response, line) = answer_query(&dns_query("example.com", 1), &map).expect("answers");
    assert_eq!(response[3] & 0x0f, 3);
    assert_eq!(line, "dns A example.com -> NXDOMAIN");
    let (response, _) = answer_query(&dns_query("a.demonware.net", 28), &map).expect("answers");
    assert_eq!((response[3] & 0x0f, response[7]), (0, 0));
}

#[test]
fn captured_packets_name_the_outbound_attempt_and_skip_loopback() {
    let mut tcp_syn = vec![0u8; 40];
    tcp_syn[0] = 0x45;
    tcp_syn[9] = 6;
    tcp_syn[16..20].copy_from_slice(&[1, 1, 1, 1]);
    tcp_syn[22..24].copy_from_slice(&443u16.to_be_bytes());
    tcp_syn[33] = 0x02;
    assert_eq!(
        describe_ipv4_packet(&tcp_syn).as_deref(),
        Some("tcp connect 1.1.1.1:443")
    );
    let mut udp = vec![0u8; 28];
    udp[0] = 0x45;
    udp[9] = 17;
    udp[16..20].copy_from_slice(&[8, 8, 8, 8]);
    udp[22..24].copy_from_slice(&3074u16.to_be_bytes());
    assert_eq!(
        describe_ipv4_packet(&udp).as_deref(),
        Some("udp send 8.8.8.8:3074")
    );
    udp[16..20].copy_from_slice(&[127, 0, 0, 1]);
    assert_eq!(describe_ipv4_packet(&udp), None);
    let mut v6 = vec![0u8; 48];
    v6[0] = 0x60;
    v6[6] = 17;
    v6[24] = 0xff;
    assert_eq!(describe_ipv6_packet(&v6), None);
    v6[24] = 0x26;
    v6[39] = 1;
    v6[42..44].copy_from_slice(&53u16.to_be_bytes());
    assert_eq!(
        describe_ipv6_packet(&v6).as_deref(),
        Some("udp send [2600::1]:53")
    );
}

fn tool_works(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .output()
        .is_ok_and(|output| output.status.success())
}

fn build_probe(out_dir: &Path) -> Result<PathBuf, String> {
    let home = dirs::home_dir().ok_or("no home folder")?;
    let xwin = home.join(XWIN_CACHE);
    if !xwin.is_dir() {
        return Err(format!("no Windows SDK cache at {}", xwin.display()));
    }
    let sysroot = Command::new("rustc")
        .args(["--print", "sysroot"])
        .output()
        .map_err(|error| error.to_string())?;
    let sysroot = PathBuf::from(String::from_utf8_lossy(&sysroot.stdout).trim());
    let linker = std::fs::read_dir(sysroot.join("lib/rustlib"))
        .map_err(|error| error.to_string())?
        .flatten()
        .map(|entry| entry.path().join("bin/rust-lld"))
        .find(|path| path.is_file())
        .ok_or("rustc ships no rust-lld")?;
    let exe = out_dir.join("probe.exe");
    let library = |sub: &str| format!("native={}", xwin.join(sub).display());
    let output = Command::new("rustc")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(["--edition", "2024", "--target", WINDOWS_TARGET])
        .arg("-C")
        .arg(format!("linker={}", linker.display()))
        .args([
            "-C",
            "linker-flavor=lld-link",
            "-C",
            "target-feature=+crt-static",
        ])
        .args(["-L", &library("crt/lib/x86_64")])
        .args(["-L", &library("sdk/lib/um/x86_64")])
        .args(["-L", &library("sdk/lib/ucrt/x86_64")])
        .arg(PROBE_SOURCE)
        .arg("-o")
        .arg(&exe)
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(exe)
    } else {
        Err(String::from_utf8_lossy(&output.stderr).into_owned())
    }
}

#[test]
fn proton_game_in_isolated_mode_reaches_only_loopback_and_every_attempt_is_logged() {
    if !tool_works("umu-run", &["--help"]) || !tool_works("unshare", &["--user", "--net", "true"]) {
        eprintln!("skipped: needs umu-run and unprivileged user namespaces");
        return;
    }
    let dir = fresh_dir("isolated_launch");
    let probe = match build_probe(&dir) {
        Ok(probe) => probe,
        Err(reason) => {
            eprintln!("skipped: cannot build the Windows probe: {reason}");
            return;
        }
    };
    let home = dirs::home_dir().expect("home folder");
    let roots = candidate_steam_roots(Some(&home), None);
    let stored = BTreeMap::from([
        (
            ISOLATE_NETWORK_SETTING_ID.to_owned(),
            SettingValue::Bool(true),
        ),
        (
            ISOLATION_NAMES_SETTING_ID.to_owned(),
            SettingValue::Text("*.example.invalid=127.0.0.9".to_owned()),
        ),
    ]);
    let settings = Settings::resolve(&isolation_fields(), &stored, &home.to_string_lossy(), None);
    let context = WrapperContext {
        wrapper: LaunchWrapper::Umu {
            proton: ProtonChoice::Discover,
            game_id: "umu-0".to_owned(),
        },
        prefix_dir: Some(dir.join("prefix")),
        settings,
        steam_roots: roots,
        home: home.to_string_lossy().into_owned(),
        isolation_helper: Some(PathBuf::from(env!(
            "CARGO_BIN_EXE_kindred_isolation_helper"
        ))),
    };
    std::fs::create_dir_all(dir.join("prefix")).expect("prefix dir");
    let report_path = dir.join("probe-report.txt");
    let wrapped = context.wrap_for(
        false,
        probe.display().to_string(),
        vec![report_path.display().to_string()],
    );
    assert_eq!(wrapped.program, "unshare");
    let output = Command::new(&wrapped.program)
        .args(&wrapped.args)
        .envs(wrapped.envs.iter().map(|(key, value)| (key, value)))
        .output()
        .expect("the wrapped launch starts");
    let stdout = std::fs::read_to_string(&report_path).unwrap_or_default();
    let stderr = String::from_utf8_lossy(&output.stderr);
    let report = format!("probe report:\n{stdout}\nstderr:\n{stderr}");
    for line in [
        "resolve ops2-pc-auth.prod.demonware.net failed",
        "resolve example.com failed",
        "tcp 1.1.1.1:443 failed",
        "loopback echo echo",
    ] {
        assert!(stdout.contains(line), "missing `{line}`\n{report}");
    }
    assert!(!stdout.contains("connected"), "{report}");
    for line in [
        "dns A ops2-pc-auth.prod.demonware.net -> NXDOMAIN",
        "dns A example.com -> NXDOMAIN",
        "tcp connect 1.1.1.1:443",
        "udp send 8.8.8.8:3074",
    ] {
        assert!(
            stderr.contains(line),
            "missing `{line}` in the log\n{report}"
        );
    }
}

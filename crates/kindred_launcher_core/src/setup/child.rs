use std::io::{BufRead, BufReader, Read};
use std::process::{Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crate::profile::expand_placeholders;
use crate::proton::WrappedCommand;
use crate::setup::{
    CHILD_POLL_MILLISECONDS, CommandSpec, CommandWrapper, LogLevel, PROGRESS_PROTOCOL_VERSION,
    ProtocolLine, Reporter, SetupContext, SetupError, parse_protocol_line,
};

enum ChildLine {
    Stdout(String),
    Stderr(String),
}

#[derive(Default)]
struct Terminal {
    cancelled: bool,
    error: Option<String>,
}

pub fn run_command(
    spec: &CommandSpec,
    context: &SetupContext,
    cancel: &AtomicBool,
    reporter: &Reporter,
) -> Result<(), SetupError> {
    let expand = |text: &str| {
        expand_placeholders(
            text,
            &context.exe,
            &context.game_dir.display().to_string(),
            &context.home,
        )
    };
    let args: Vec<String> = spec.args.iter().map(|arg| expand(arg)).collect();
    let wrapped = match (&spec.wrapper, &context.wrapper) {
        (CommandWrapper::Inherit, Some(wrapper)) => {
            wrapper.wrap_without_isolation(expand(&spec.program), args)
        }
        _ => WrappedCommand {
            program: expand(&spec.program),
            args,
            envs: Vec::new(),
        },
    };
    let program = wrapped.program;
    let mut command = Command::new(&program);
    command
        .args(&wrapped.args)
        .envs(wrapped.envs.iter().map(|(key, value)| (key, value)))
        .envs(spec.env.iter().map(|(key, value)| (key, expand(value))))
        .current_dir(&context.game_dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    put_in_own_process_group(&mut command);
    let mut child = command
        .spawn()
        .map_err(|error| SetupError::Command(format!("could not start {program}: {error}")))?;
    let mut stdin = child.stdin.take();
    let (sender, receiver) = mpsc::channel();
    if let Some(stdout) = child.stdout.take() {
        spawn_reader(stdout, sender.clone(), ChildLine::Stdout);
    }
    if let Some(stderr) = child.stderr.take() {
        spawn_reader(stderr, sender.clone(), ChildLine::Stderr);
    }
    drop(sender);
    let mut terminal = Terminal::default();
    let mut kill_at: Option<Instant> = None;
    let mut killed = false;
    let mut cancel_requested = false;
    let status = loop {
        if cancel.load(Ordering::Relaxed) && !cancel_requested {
            cancel_requested = true;
            drop(stdin.take());
            kill_at = Some(Instant::now() + context.cancel_grace);
        }
        if !killed && kill_at.is_some_and(|deadline| Instant::now() >= deadline) {
            killed = true;
            kill_process_tree(&mut child);
        }
        match receiver.recv_timeout(Duration::from_millis(CHILD_POLL_MILLISECONDS)) {
            Ok(line) => handle_line(line, reporter, &mut terminal),
            Err(RecvTimeoutError::Timeout) => {
                if let Some(status) = child.try_wait().ok().flatten() {
                    while let Ok(line) = receiver.try_recv() {
                        handle_line(line, reporter, &mut terminal);
                    }
                    break status;
                }
            }
            Err(RecvTimeoutError::Disconnected) => {
                break child.wait().map_err(|error| {
                    SetupError::Command(format!("could not wait for {program}: {error}"))
                })?;
            }
        }
    };
    outcome_of(&program, &terminal, status, cancel_requested)
}

fn spawn_reader(
    pipe: impl Read + Send + 'static,
    sender: Sender<ChildLine>,
    wrap: fn(String) -> ChildLine,
) {
    std::thread::spawn(move || {
        for raw in BufReader::new(pipe).split(b'\n').map_while(Result::ok) {
            let text = String::from_utf8_lossy(&raw)
                .trim_end_matches('\r')
                .to_owned();
            if sender.send(wrap(text)).is_err() {
                break;
            }
        }
    });
}

fn outcome_of(
    program: &str,
    terminal: &Terminal,
    status: ExitStatus,
    cancel_requested: bool,
) -> Result<(), SetupError> {
    if let Some(message) = &terminal.error {
        return Err(SetupError::Command(message.clone()));
    }
    if terminal.cancelled || (cancel_requested && !status.success()) {
        return Err(SetupError::Cancelled);
    }
    if !status.success() {
        return Err(SetupError::Command(format!(
            "{program} exited with {status}"
        )));
    }
    Ok(())
}

fn handle_line(line: ChildLine, reporter: &Reporter, terminal: &mut Terminal) {
    let text = match line {
        ChildLine::Stderr(text) => {
            reporter.log(LogLevel::Warn, &text);
            return;
        }
        ChildLine::Stdout(text) => text,
    };
    match parse_protocol_line(&text) {
        ProtocolLine::Hello { protocol } => {
            if protocol != PROGRESS_PROTOCOL_VERSION {
                reporter.log(
                    LogLevel::Warn,
                    &format!("the command speaks progress protocol {protocol}, not {PROGRESS_PROTOCOL_VERSION}"),
                );
            }
        }
        ProtocolLine::Stage { id, title } => reporter.stage(&id, &title),
        ProtocolLine::Progress {
            stage,
            done,
            total,
            unit,
        } => reporter.progress(stage.as_deref(), done, total, &unit),
        ProtocolLine::Log { level, message } => reporter.log(level, &message),
        ProtocolLine::Done => {}
        ProtocolLine::Error { message } => terminal.error = Some(message),
        ProtocolLine::Cancelled => terminal.cancelled = true,
        ProtocolLine::Text(text) => reporter.log(LogLevel::Info, &text),
    }
}

#[cfg(unix)]
fn put_in_own_process_group(command: &mut Command) {
    use std::os::unix::process::CommandExt;

    command.process_group(0);
}

#[cfg(not(unix))]
fn put_in_own_process_group(_command: &mut Command) {}

#[cfg(unix)]
fn kill_process_tree(child: &mut std::process::Child) {
    let group = format!("-{}", child.id());
    let _ = Command::new("kill").args(["-KILL", "--", &group]).status();
    let _ = child.kill();
}

#[cfg(not(unix))]
fn kill_process_tree(child: &mut std::process::Child) {
    let _ = Command::new("taskkill")
        .args(["/T", "/F", "/PID", &child.id().to_string()])
        .status();
    let _ = child.kill();
}

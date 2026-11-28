use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use kindred_launcher_core::setup::{
    LogLevel, Reporter, SetupContext, SetupError, SetupEvent, run_command,
};

use crate::scratch::fresh_dir;
use crate::setup_support::{command_spec, context_in};

fn run_collecting(
    mode: &[&str],
    context: &SetupContext,
) -> (Result<(), SetupError>, Vec<SetupEvent>) {
    let (sender, receiver) = mpsc::channel();
    let result = run_command(
        &command_spec("cmd", mode),
        context,
        &AtomicBool::new(false),
        &Reporter::new(sender, "cmd"),
    );
    (result, receiver.try_iter().collect())
}

fn log_messages(events: &[SetupEvent]) -> Vec<(LogLevel, String)> {
    events
        .iter()
        .filter_map(|event| match event {
            SetupEvent::Log { level, message, .. } => Some((*level, message.clone())),
            _ => None,
        })
        .collect()
}

fn cancel_after_first_progress(mode: &str, grace: Duration) -> (Result<(), SetupError>, Duration) {
    let dir = fresh_dir(&format!("command_cancel_{mode}"));
    let mut context = context_in(&dir);
    context.cancel_grace = grace;
    let cancel = Arc::new(AtomicBool::new(false));
    let (sender, receiver) = mpsc::channel();
    let worker_cancel = Arc::clone(&cancel);
    let spec = command_spec("cmd", &[mode]);
    let started = Instant::now();
    let worker = std::thread::spawn(move || {
        run_command(
            &spec,
            &context,
            &worker_cancel,
            &Reporter::new(sender, "cmd"),
        )
    });
    loop {
        match receiver.recv_timeout(Duration::from_secs(30)) {
            Ok(SetupEvent::Progress { .. }) => break,
            Ok(_) => {}
            Err(_) => panic!("the child never reported progress"),
        }
    }
    cancel.store(true, Ordering::Relaxed);
    let result = worker.join().expect("worker joins");
    (result, started.elapsed())
}

#[test]
fn forwards_stage_progress_and_log_events_in_order() {
    let context = context_in(&fresh_dir("command_ok"));
    let (result, events) = run_collecting(&["ok"], &context);
    result.expect("the command succeeds");
    let progress: Vec<(u64, Option<u64>)> = events
        .iter()
        .filter_map(|event| match event {
            SetupEvent::Progress {
                stage, done, total, ..
            } => {
                assert_eq!(stage.as_deref(), Some("fetch"));
                Some((*done, *total))
            }
            _ => None,
        })
        .collect();
    assert_eq!(progress, vec![(50, Some(200)), (200, None)]);
    assert!(events.contains(&SetupEvent::Stage {
        step_id: "cmd".to_owned(),
        stage_id: "fetch".to_owned(),
        title: "Fetching".to_owned(),
    }));
    assert_eq!(
        log_messages(&events),
        vec![(LogLevel::Warn, "careful".to_owned())]
    );
}

#[test]
fn an_error_event_fails_the_step_with_its_message() {
    let context = context_in(&fresh_dir("command_error"));
    let (result, _) = run_collecting(&["fail"], &context);
    match result {
        Err(SetupError::Command(message)) => assert_eq!(message, "the warm-up failed"),
        other => panic!("expected a command error, got {other:?}"),
    }
}

#[test]
fn garbage_lines_become_log_text_and_stderr_goes_to_the_log() {
    let context = context_in(&fresh_dir("command_garbage"));
    let (result, events) = run_collecting(&["garbage"], &context);
    result.expect("garbage does not fail the command");
    let logs = log_messages(&events);
    for expected in [
        "plain text line",
        r#"{"event":"progress","done":"#,
        r#"{"unrelated":true}"#,
    ] {
        assert!(
            logs.contains(&(LogLevel::Info, expected.to_owned())),
            "{expected}"
        );
    }
    assert!(logs.contains(&(LogLevel::Warn, "on stderr".to_owned())));
}

#[test]
fn closing_stdin_lets_the_command_cancel_itself_without_a_kill() {
    let (result, elapsed) = cancel_after_first_progress("wait-cancel", Duration::from_secs(30));
    assert!(matches!(result, Err(SetupError::Cancelled)), "{result:?}");
    assert!(elapsed < Duration::from_secs(25), "{elapsed:?}");
}

#[test]
fn a_command_that_ignores_cancel_is_killed_after_the_grace_period() {
    let (result, elapsed) = cancel_after_first_progress("stubborn", Duration::from_millis(300));
    assert!(matches!(result, Err(SetupError::Cancelled)), "{result:?}");
    assert!(elapsed < Duration::from_secs(60), "{elapsed:?}");
}

#[test]
fn a_missing_program_is_a_command_error() {
    let context = context_in(&fresh_dir("command_missing"));
    let mut spec = command_spec("cmd", &["ok"]);
    spec.program = "/nonexistent/kindred-no-such-program".to_owned();
    let result = run_command(
        &spec,
        &context,
        &AtomicBool::new(false),
        &Reporter::silent("cmd"),
    );
    assert!(matches!(result, Err(SetupError::Command(_))), "{result:?}");
}

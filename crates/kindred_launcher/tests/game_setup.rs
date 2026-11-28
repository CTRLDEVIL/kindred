use std::path::PathBuf;
use std::time::{Duration, Instant};

use kindred_launcher::game_setup::{SetupFlow, SetupPhase, StepState};
use kindred_launcher_core::setup::{
    CommandSpec, CommandWrapper, ExpectedFile, SETUP_STATE_FILE_NAME, SetupContext, SetupEvent,
    SetupOutcome, SetupState, SetupStep, VerifySpec,
};
use sha2::{Digest, Sha256};

const FAKE_CHILD: &str = env!("CARGO_BIN_EXE_kindred_launcher_fake_setup_child");
const WAIT_LIMIT_SECONDS: u64 = 30;
const PUMP_PAUSE_MILLISECONDS: u64 = 20;
const KEY_BYTES: &[u8] = b"game key file";
const KEY_FILE_NAME: &str = "game.exe";
const VERIFY_ID: &str = "verify";
const WARM_ID: &str = "warm";

fn fresh_dir(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/test-scratch/kindred_launcher_game_setup")
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("game")).expect("scratch dir is creatable");
    std::fs::write(dir.join("game").join(KEY_FILE_NAME), KEY_BYTES).expect("key file writes");
    dir
}

fn context_in(dir: &std::path::Path) -> SetupContext {
    SetupContext::new(dir.join("game"), dir.join("work"), "kindred-test")
}

fn verify_step() -> SetupStep {
    SetupStep::VerifyGameFiles(VerifySpec {
        id: VERIFY_ID.to_owned(),
        title: "Check the game".to_owned(),
        version: "1.0".to_owned(),
        files: vec![ExpectedFile {
            path: KEY_FILE_NAME.to_owned(),
            size: KEY_BYTES.len() as u64,
            sha256: Some(
                Sha256::digest(KEY_BYTES)
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect(),
            ),
        }],
    })
}

fn warm_step(args: &[&str]) -> SetupStep {
    SetupStep::RunCommand(CommandSpec {
        id: WARM_ID.to_owned(),
        title: "Warm up".to_owned(),
        program: FAKE_CHILD.to_owned(),
        args: args.iter().map(|arg| (*arg).to_owned()).collect(),
        env: Vec::new(),
        done_marker: None,
        done_key: None,
        wrapper: CommandWrapper::None,
    })
}

fn saved_in(dir: &std::path::Path) -> SetupState {
    SetupState::load(
        &dir.join("work").join(SETUP_STATE_FILE_NAME),
        &dir.join("game"),
    )
}

fn flow_for(dir: &std::path::Path, steps: Vec<SetupStep>) -> SetupFlow {
    let mut flow = SetupFlow::default();
    flow.replace(steps, &saved_in(dir));
    flow
}

fn pump_until(flow: &mut SetupFlow, reached: impl Fn(&SetupFlow) -> bool) {
    let deadline = Instant::now() + Duration::from_secs(WAIT_LIMIT_SECONDS);
    loop {
        flow.poll();
        if reached(flow) {
            return;
        }
        assert!(Instant::now() < deadline, "the setup did not settle");
        std::thread::sleep(Duration::from_millis(PUMP_PAUSE_MILLISECONDS));
    }
}

fn settled(flow: &SetupFlow) -> bool {
    !flow.running()
}

fn states(flow: &SetupFlow) -> Vec<StepState> {
    flow.rows().iter().map(|row| row.state.clone()).collect()
}

#[test]
fn a_fresh_setup_runs_every_step_then_asks_for_the_launch_once() {
    let dir = fresh_dir("fresh");
    let mut flow = flow_for(&dir, vec![verify_step(), warm_step(&["ok"])]);
    assert!(flow.needs_setup());
    assert_eq!(flow.phase(), SetupPhase::Idle);
    assert_eq!(states(&flow), vec![StepState::Waiting, StepState::Waiting]);
    flow.start(context_in(&dir));
    assert!(flow.running());
    pump_until(&mut flow, settled);
    assert_eq!(flow.phase(), SetupPhase::Completed);
    assert_eq!(states(&flow), vec![StepState::Done, StepState::Done]);
    assert!(!flow.needs_setup());
    assert!(flow.take_launch());
    assert!(!flow.take_launch());
}

#[test]
fn a_finished_setup_needs_no_steps_the_next_time_and_launches_straight_away() {
    let dir = fresh_dir("all-done");
    let steps = vec![verify_step(), warm_step(&["ok"])];
    let mut first = flow_for(&dir, steps.clone());
    first.start(context_in(&dir));
    pump_until(&mut first, settled);
    let mut later = flow_for(&dir, steps);
    assert!(!later.needs_setup());
    assert_eq!(states(&later), vec![StepState::Done, StepState::Done]);
    later.start(context_in(&dir));
    assert_eq!(later.phase(), SetupPhase::Completed);
    assert!(later.take_launch());
}

#[test]
fn a_cancel_keeps_finished_steps_and_resumes_at_the_first_unfinished_one() {
    let dir = fresh_dir("cancel");
    let mut flow = flow_for(&dir, vec![verify_step(), warm_step(&["wait-cancel"])]);
    flow.start(context_in(&dir));
    pump_until(&mut flow, |flow| flow.rows()[1].state == StepState::Running);
    flow.cancel();
    assert!(flow.cancel_requested());
    pump_until(&mut flow, settled);
    assert_eq!(flow.phase(), SetupPhase::Cancelled);
    assert_eq!(states(&flow), vec![StepState::Done, StepState::Waiting]);
    assert!(!flow.take_launch());
    flow.replace(vec![verify_step(), warm_step(&["ok"])], &saved_in(&dir));
    assert_eq!(states(&flow), vec![StepState::Done, StepState::Waiting]);
    flow.start(context_in(&dir));
    pump_until(&mut flow, settled);
    assert_eq!(flow.phase(), SetupPhase::Completed);
    assert!(flow.take_launch());
}

#[test]
fn a_failed_step_shows_its_error_and_a_retry_finishes_it() {
    let dir = fresh_dir("retry");
    let marker = dir.join("marker");
    let marker_text = marker.display().to_string();
    let mut flow = flow_for(
        &dir,
        vec![verify_step(), warm_step(&["needs-marker", &marker_text])],
    );
    flow.start(context_in(&dir));
    pump_until(&mut flow, settled);
    assert_eq!(flow.phase(), SetupPhase::Failed);
    let StepState::Failed(message) = &flow.rows()[1].state else {
        panic!("the warm-up row did not fail: {:?}", flow.rows());
    };
    assert!(message.contains("marker missing"), "{message}");
    assert_eq!(flow.rows()[0].state, StepState::Done);
    assert!(!flow.take_launch());
    std::fs::write(&marker, b"here").expect("marker writes");
    flow.start(context_in(&dir));
    pump_until(&mut flow, settled);
    assert_eq!(flow.phase(), SetupPhase::Completed);
    assert_eq!(states(&flow), vec![StepState::Done, StepState::Done]);
    assert!(flow.take_launch());
}

#[test]
fn a_changed_game_file_fails_the_verify_step_and_nothing_after_it_runs() {
    let dir = fresh_dir("changed-file");
    std::fs::write(dir.join("game").join(KEY_FILE_NAME), b"tampered key!!").expect("file writes");
    let mut flow = flow_for(&dir, vec![verify_step(), warm_step(&["ok"])]);
    flow.start(context_in(&dir));
    pump_until(&mut flow, settled);
    assert_eq!(flow.phase(), SetupPhase::Failed);
    assert!(matches!(flow.rows()[0].state, StepState::Failed(_)));
    assert_eq!(flow.rows()[1].state, StepState::Waiting);
}

#[test]
fn events_move_the_rows_the_stage_text_and_the_percent() {
    let dir = fresh_dir("events");
    let mut flow = flow_for(&dir, vec![verify_step(), warm_step(&["ok"])]);
    assert_eq!(flow.percent(), 0);
    flow.apply(SetupEvent::StepStarted {
        index: 0,
        id: VERIFY_ID.to_owned(),
        title: "Check the game".to_owned(),
    });
    assert_eq!(flow.rows()[0].state, StepState::Running);
    assert_eq!(flow.stage_label(), "Verifying…");
    flow.apply(SetupEvent::Progress {
        step_id: VERIFY_ID.to_owned(),
        stage: None,
        done: 50,
        total: Some(100),
        unit: "bytes".to_owned(),
    });
    assert_eq!(flow.percent(), 25);
    flow.apply(SetupEvent::Stage {
        step_id: VERIFY_ID.to_owned(),
        stage_id: "hashing".to_owned(),
        title: "Hashing".to_owned(),
    });
    assert_eq!(flow.stage_label(), "Hashing");
    flow.apply(SetupEvent::StepFinished {
        index: 0,
        id: VERIFY_ID.to_owned(),
    });
    assert_eq!(flow.percent(), 50);
    flow.apply(SetupEvent::StepStarted {
        index: 1,
        id: WARM_ID.to_owned(),
        title: "Warm up".to_owned(),
    });
    assert_eq!(flow.stage_label(), "Warming up…");
    flow.apply(SetupEvent::Finished(SetupOutcome::Failed {
        step_id: WARM_ID.to_owned(),
        message: "no".to_owned(),
    }));
    assert_eq!(flow.phase(), SetupPhase::Failed);
    assert_eq!(flow.rows()[1].state, StepState::Failed("no".to_owned()));
}

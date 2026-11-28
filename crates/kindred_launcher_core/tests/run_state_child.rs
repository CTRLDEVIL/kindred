#![cfg(unix)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use kindred_launcher_core::run_state::{GameRunState, TrackedRun, game_run_state};
use kindred_launcher_core::second_copy::{CopyCommand, SecondCopy, start_second_copy_to};

const SLEEP_SECONDS: &str = "1";
const WAIT_LIMIT_SECONDS: u64 = 20;
const POLL_MILLIS: u64 = 20;

fn start(sleep_seconds: &str) -> (SecondCopy, Instant) {
    let command = CopyCommand {
        program: PathBuf::from("sleep"),
        args: vec![sleep_seconds.into()],
        envs: Vec::new(),
        current_dir: PathBuf::from("."),
    };
    let copy = start_second_copy_to(&command, None).expect("sleep starts");
    (copy, Instant::now())
}

fn wait_for_exit(copy: &SecondCopy) -> kindred_launcher_core::second_copy::CopyExit {
    let deadline = Instant::now() + Duration::from_secs(WAIT_LIMIT_SECONDS);
    while Instant::now() < deadline {
        if let Some(exit) = copy.take_output().exit {
            return exit;
        }
        std::thread::sleep(Duration::from_millis(POLL_MILLIS));
    }
    panic!("the fake child never exited");
}

#[test]
fn a_spawned_child_goes_from_starting_to_running_to_exited() {
    let (copy, started_at) = start(SLEEP_SECONDS);
    assert!(copy.pid() > 1);
    let live = [TrackedRun {
        started_at,
        exit: None,
    }];
    assert_eq!(
        game_run_state(&live, None, Instant::now()),
        GameRunState::Starting
    );
    assert_eq!(
        game_run_state(&live, Some(Instant::now()), Instant::now()),
        GameRunState::Running { since: started_at }
    );
    let exit = wait_for_exit(&copy);
    let done = [TrackedRun {
        started_at,
        exit: Some(exit),
    }];
    assert!(matches!(
        game_run_state(&done, None, Instant::now()),
        GameRunState::Exited { code: Some(0), .. }
    ));
}

#[test]
fn a_child_ended_through_its_tree_exits_without_a_code() {
    let (copy, started_at) = start("60");
    copy.end_tree();
    let exit = wait_for_exit(&copy);
    assert_eq!(exit.code, None);
    let done = [TrackedRun {
        started_at,
        exit: Some(exit),
    }];
    assert!(matches!(
        game_run_state(&done, None, Instant::now()),
        GameRunState::Exited { code: None, .. }
    ));
}

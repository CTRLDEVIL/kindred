use std::path::PathBuf;
use std::time::{Duration, Instant};

use kindred_launcher::launcher::GameRunState;
use kindred_launcher_core::second_copy::{CopyCommand, start_second_copy_to};

use crate::one_game::solo_launcher;

const WAIT_LIMIT_SECONDS: u64 = 20;
const POLL_MILLIS: u64 = 20;

fn sleeper(seconds: &str) -> CopyCommand {
    CopyCommand {
        program: PathBuf::from("sleep"),
        args: vec![seconds.into()],
        envs: Vec::new(),
        current_dir: PathBuf::from("."),
    }
}

#[test]
fn a_tracked_game_goes_from_starting_to_running_to_exited() {
    let mut launcher = solo_launcher();
    assert_eq!(launcher.game_state(), GameRunState::NotRunning);
    let copy = start_second_copy_to(&sleeper("1"), None).expect("sleep starts");
    launcher.track_copy(copy);
    assert_eq!(launcher.game_state(), GameRunState::Starting);
    assert!(launcher.games_stoppable());
    launcher.game_seen_since = Some(Instant::now());
    assert!(matches!(
        launcher.game_state(),
        GameRunState::Running { .. }
    ));
    launcher.game_seen_since = None;
    let deadline = Instant::now() + Duration::from_secs(WAIT_LIMIT_SECONDS);
    while launcher.game_state().is_active() && Instant::now() < deadline {
        launcher.step_two_copies(0.0);
        std::thread::sleep(Duration::from_millis(POLL_MILLIS));
    }
    assert!(matches!(
        launcher.game_state(),
        GameRunState::Exited { code: Some(0), .. }
    ));
}

#[test]
fn stop_games_ends_the_tracked_tree_and_forgets_the_run() {
    let mut launcher = solo_launcher();
    let copy = start_second_copy_to(&sleeper("60"), None).expect("sleep starts");
    launcher.track_copy(copy);
    launcher.stop_games_on_exit();
    assert_eq!(launcher.game_state(), GameRunState::NotRunning);
    assert!(!launcher.games_stoppable());
}

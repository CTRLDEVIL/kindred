use std::time::{Duration, Instant};

use kindred_launcher_core::run_state::{
    GameRunState, STARTING_SECONDS_LIMIT, TrackedRun, game_run_state,
};
use kindred_launcher_core::second_copy::CopyExit;

const WELL_PAST_STARTING_SECONDS: u64 = STARTING_SECONDS_LIMIT + 5;

fn ago(now: Instant, seconds: u64) -> Instant {
    now - Duration::from_secs(seconds)
}

fn alive(started_at: Instant) -> TrackedRun {
    TrackedRun {
        started_at,
        exit: None,
    }
}

fn exited(started_at: Instant, code: Option<i32>, seconds: f64) -> TrackedRun {
    TrackedRun {
        started_at,
        exit: Some(CopyExit { code, seconds }),
    }
}

#[test]
fn nothing_tracked_and_nothing_seen_is_not_running() {
    assert_eq!(
        game_run_state(&[], None, Instant::now()),
        GameRunState::NotRunning
    );
}

#[test]
fn a_started_game_is_starting_until_its_process_is_seen_then_running() {
    let now = Instant::now();
    let run = alive(ago(now, 2));
    assert_eq!(game_run_state(&[run], None, now), GameRunState::Starting);
    assert_eq!(
        game_run_state(&[run], Some(now), now),
        GameRunState::Running {
            since: run.started_at
        }
    );
}

#[test]
fn a_wrapper_alive_long_enough_counts_as_running_even_when_unseen() {
    let now = Instant::now();
    let run = alive(ago(now, WELL_PAST_STARTING_SECONDS));
    assert_eq!(
        game_run_state(&[run], None, now),
        GameRunState::Running {
            since: run.started_at
        }
    );
}

#[test]
fn an_exit_reports_the_code_and_the_time_it_ran() {
    let now = Instant::now();
    let run = exited(ago(now, 9), Some(3), 8.5);
    assert_eq!(
        game_run_state(&[run], None, now),
        GameRunState::Exited {
            code: Some(3),
            after: Duration::from_secs_f64(8.5)
        }
    );
    let killed = exited(ago(now, 9), None, 1.0);
    assert!(matches!(
        game_run_state(&[killed], None, now),
        GameRunState::Exited { code: None, .. }
    ));
}

#[test]
fn one_copy_still_alive_keeps_the_game_running_after_the_other_exits() {
    let now = Instant::now();
    let runs = [exited(ago(now, 20), Some(0), 5.0), alive(ago(now, 10))];
    assert_eq!(
        game_run_state(&runs, Some(now), now),
        GameRunState::Running {
            since: runs[1].started_at
        }
    );
}

#[test]
fn a_game_started_elsewhere_is_running_since_it_was_first_seen() {
    let now = Instant::now();
    let seen = ago(now, 4);
    assert_eq!(
        game_run_state(&[], Some(seen), now),
        GameRunState::Running { since: seen }
    );
    assert!(game_run_state(&[], Some(seen), now).is_active());
    assert!(!GameRunState::NotRunning.is_active());
}

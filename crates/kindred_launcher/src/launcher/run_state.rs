use std::time::Instant;

use kindred_launcher_core::install::game_running;
use kindred_launcher_core::run_state::{TrackedRun, game_run_state};
use kindred_launcher_core::second_copy::{CopyCommand, SecondCopy, start_second_copy_logged};

pub use kindred_launcher_core::run_state::GameRunState;

use crate::launcher::{GAME_POLL_SECONDS, Launcher, Session};
use crate::setup::identity;
use crate::two_copies::WatchedCopy;

impl<S: Session> Launcher<S> {
    pub fn game_state(&self) -> GameRunState {
        let runs: Vec<TrackedRun> = self
            .two_copies
            .copies
            .iter()
            .map(|watched| TrackedRun {
                started_at: watched.started_at,
                exit: watched.exit,
            })
            .collect();
        game_run_state(&runs, self.game_seen_since, Instant::now())
    }

    pub fn start_game(&mut self, command: &CopyCommand, log_file_name: &str) -> Result<(), String> {
        let copy = start_second_copy_logged(command, identity(), log_file_name)?;
        self.track_copy(copy);
        Ok(())
    }

    pub fn track_copy(&mut self, copy: SecondCopy) {
        self.two_copies.games_started = true;
        self.two_copies.copies.push(WatchedCopy::new(copy));
    }

    pub fn poll_game(&mut self) {
        self.any_game_running = game_running(self.profile);
        self.game_seen_since = match (self.any_game_running, self.game_seen_since) {
            (true, Some(since)) => Some(since),
            (true, None) => Some(Instant::now()),
            (false, _) => None,
        };
    }

    pub fn poll_game_when_due(&mut self, now_seconds: f64) {
        if now_seconds - self.game_polled_at >= GAME_POLL_SECONDS {
            self.game_polled_at = now_seconds;
            self.poll_game();
        }
    }
}

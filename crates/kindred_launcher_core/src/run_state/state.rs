use std::time::{Duration, Instant};

use crate::run_state::STARTING_SECONDS_LIMIT;
use crate::second_copy::CopyExit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameRunState {
    NotRunning,
    Starting,
    Running { since: Instant },
    Exited { code: Option<i32>, after: Duration },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackedRun {
    pub started_at: Instant,
    pub exit: Option<CopyExit>,
}

impl GameRunState {
    pub fn is_active(&self) -> bool {
        matches!(self, Self::Starting | Self::Running { .. })
    }
}

pub fn game_run_state(
    runs: &[TrackedRun],
    game_seen_since: Option<Instant>,
    now: Instant,
) -> GameRunState {
    let alive_since = runs
        .iter()
        .filter(|run| run.exit.is_none())
        .map(|run| run.started_at)
        .min();
    match (alive_since, game_seen_since) {
        (Some(started), Some(_)) => GameRunState::Running { since: started },
        (Some(started), None) => {
            if now.saturating_duration_since(started) < Duration::from_secs(STARTING_SECONDS_LIMIT)
            {
                GameRunState::Starting
            } else {
                GameRunState::Running { since: started }
            }
        }
        (None, Some(seen)) => GameRunState::Running { since: seen },
        (None, None) => {
            runs.last()
                .and_then(|run| run.exit)
                .map_or(GameRunState::NotRunning, |exit| GameRunState::Exited {
                    code: exit.code,
                    after: Duration::from_secs_f64(exit.seconds),
                })
        }
    }
}

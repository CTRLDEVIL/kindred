use std::process::Child;

use kindred_launcher_core::second_copy::CopyCommand;

use crate::two_copies::WatchedCopy;

pub struct GuestPlan {
    pub command: CopyCommand,
    pub log_file_name: String,
    pub delay_seconds: f64,
    pub host_linked_at: Option<f64>,
}

#[derive(Default)]
pub struct TwoCopies {
    pub copies: Vec<WatchedCopy>,
    pub guest: Option<GuestPlan>,
    pub second_launcher: Option<Child>,
    pub games_started: bool,
}

impl GuestPlan {
    pub fn due(&mut self, host_linked: bool, now_seconds: f64) -> bool {
        if host_linked && self.host_linked_at.is_none() {
            self.host_linked_at = Some(now_seconds);
        }
        self.host_linked_at
            .is_some_and(|at| now_seconds - at >= self.delay_seconds)
    }
}

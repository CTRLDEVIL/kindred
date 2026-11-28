use std::collections::VecDeque;

use crate::panels::hub::{OverflowCounts, PANEL_QUEUE_CAPACITY};
use crate::panels::{ToGameEvent, ToOverlayEvent};

#[derive(Debug, Default)]
pub(super) struct HubState {
    pub(super) to_overlay: VecDeque<ToOverlayEvent>,
    pub(super) to_game: VecDeque<ToGameEvent>,
    pub(super) inbound: Vec<u8>,
    pub(super) overflow: OverflowCounts,
    pub(super) attached: bool,
    pub(super) panel_open: bool,
}

impl HubState {
    pub(super) fn attach(&mut self) {
        if self.attached {
            return;
        }
        self.attached = true;
        if self.panel_open {
            self.to_game.push_front(ToGameEvent::PanelOpen(true));
        }
        self.to_game.push_front(ToGameEvent::Hello);
    }

    pub(super) fn push_to_overlay(&mut self, event: ToOverlayEvent) -> Option<String> {
        if self.to_overlay.len() >= PANEL_QUEUE_CAPACITY {
            self.overflow.to_overlay += 1;
            return Some(overflow_message("to the overlay", self.overflow.to_overlay));
        }
        self.to_overlay.push_back(event);
        None
    }

    pub(super) fn push_to_game(&mut self, event: ToGameEvent) -> Option<String> {
        if self.to_game.len() >= PANEL_QUEUE_CAPACITY {
            self.overflow.to_game += 1;
            return Some(overflow_message("to the game", self.overflow.to_game));
        }
        self.to_game.push_back(event);
        None
    }
}

fn overflow_message(direction: &str, dropped: u64) -> String {
    format!("panels: queue {direction} is full, {dropped} dropped so far")
}

pub(super) fn worth_logging(dropped: u64) -> bool {
    dropped.is_power_of_two()
}

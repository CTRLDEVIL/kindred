use std::sync::{Mutex, MutexGuard};

use crate::panels::hub::hub_state::{HubState, worth_logging};
use crate::panels::{
    OverflowCounts, PanelInvoke, PanelReply, PanelSchema, PanelValue, ToGameEvent, ToOverlayEvent,
};

pub struct PanelHub {
    pub(super) state: Mutex<HubState>,
    pub(super) log: fn(&str),
}

impl PanelHub {
    pub fn new() -> Self {
        Self::with_logger(ignore_log)
    }

    pub fn with_logger(log: fn(&str)) -> Self {
        Self {
            state: Mutex::new(HubState::default()),
            log,
        }
    }

    pub fn set_schema(&self, schema: PanelSchema) {
        self.push_from_game(ToOverlayEvent::Schema(schema));
    }

    pub fn push_values(&self, values: Vec<(u32, PanelValue)>) {
        self.push_from_game(ToOverlayEvent::Values(values));
    }

    pub fn push_list_entries(&self, item_id: u32, entries: Vec<(u32, String)>) {
        self.push_from_game(ToOverlayEvent::ListEntries { item_id, entries });
    }

    pub fn reply(&self, request_id: u32, ok: bool, message: impl Into<String>) {
        self.push_from_game(ToOverlayEvent::Reply(PanelReply {
            request_id,
            ok,
            message: message.into(),
        }));
    }

    pub fn take_events(&self) -> Vec<ToGameEvent> {
        let mut state = self.lock();
        state.attach();
        state.to_game.drain(..).collect()
    }

    pub fn take_invokes(&self) -> Vec<PanelInvoke> {
        self.take_events()
            .into_iter()
            .filter_map(|event| match event {
                ToGameEvent::Invoke(invoke) => Some(invoke),
                ToGameEvent::Hello | ToGameEvent::PanelOpen(_) => None,
            })
            .collect()
    }

    pub fn take_overlay_events(&self) -> Vec<ToOverlayEvent> {
        self.lock().to_overlay.drain(..).collect()
    }

    pub fn send_invoke(&self, invoke: PanelInvoke) {
        self.push_to_game(ToGameEvent::Invoke(invoke));
    }

    pub fn set_panel_open(&self, open: bool) {
        let mut state = self.lock();
        if state.panel_open == open {
            return;
        }
        state.panel_open = open;
        if state.attached {
            let notice = state.push_to_game(ToGameEvent::PanelOpen(open));
            drop(state);
            self.log_overflow(notice);
        }
    }

    pub fn overflow_counts(&self) -> OverflowCounts {
        self.lock().overflow
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, HubState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub(super) fn push_from_game(&self, event: ToOverlayEvent) {
        let mut state = self.lock();
        state.attach();
        let notice = state.push_to_overlay(event);
        let dropped = state.overflow.to_overlay;
        drop(state);
        if worth_logging(dropped) {
            self.log_overflow(notice);
        }
    }

    fn push_to_game(&self, event: ToGameEvent) {
        let mut state = self.lock();
        let notice = state.push_to_game(event);
        let dropped = state.overflow.to_game;
        drop(state);
        if worth_logging(dropped) {
            self.log_overflow(notice);
        }
    }

    pub(super) fn log_overflow(&self, notice: Option<String>) {
        if let Some(line) = notice {
            (self.log)(&line);
        }
    }
}

impl Default for PanelHub {
    fn default() -> Self {
        Self::new()
    }
}

fn ignore_log(_line: &str) {}

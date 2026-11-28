use kindred_panel_wire::{FrameError, ToOverlay, decode_frame, peek_frame_len};

use crate::panels::ToOverlayEvent;
use crate::panels::hub::hub_state::worth_logging;
use crate::panels::hub::{
    PANEL_INBOUND_BYTES_CAPACITY, PANEL_SEND_MALFORMED, PANEL_SEND_OVERFLOW, PanelHub,
};

impl PanelHub {
    pub fn accept_frames(&self, bytes: &[u8]) -> i32 {
        let mut notices = Vec::new();
        let mut state = self.lock();
        state.attach();
        if state.inbound.len() + bytes.len() > PANEL_INBOUND_BYTES_CAPACITY {
            state.overflow.inbound_bytes += 1;
            state.inbound.clear();
            let dropped = state.overflow.inbound_bytes;
            drop(state);
            if worth_logging(dropped) {
                (self.log)("panels: inbound bytes over the limit, stream reset");
            }
            return PANEL_SEND_OVERFLOW;
        }
        state.inbound.extend_from_slice(bytes);
        let mut accepted = 0_i32;
        let mut dropped_frames = 0_u32;
        let mut broken = false;
        loop {
            let total = match peek_frame_len(&state.inbound) {
                Ok(total) => total,
                Err(FrameError::Incomplete) => break,
                Err(_) => {
                    broken = true;
                    break;
                }
            };
            if state.inbound.len() < total {
                break;
            }
            let decoded = decode_frame::<ToOverlay>(&state.inbound[..total])
                .ok()
                .and_then(|(message, _)| ToOverlayEvent::from_wire(&message).ok());
            state.inbound.drain(..total);
            let Some(event) = decoded else {
                state.overflow.malformed_frames += 1;
                notices.push("panels: a frame was malformed or spoke another protocol".to_owned());
                continue;
            };
            match state.push_to_overlay(event) {
                None => accepted += 1,
                Some(notice) => {
                    dropped_frames += 1;
                    if worth_logging(state.overflow.to_overlay) {
                        notices.push(notice);
                    }
                }
            }
        }
        if broken {
            state.inbound.clear();
            state.overflow.malformed_frames += 1;
            notices.push("panels: a frame header was invalid, stream reset".to_owned());
        }
        drop(state);
        for notice in notices {
            (self.log)(&notice);
        }
        if broken && accepted == 0 {
            PANEL_SEND_MALFORMED
        } else if accepted == 0 && dropped_frames > 0 {
            PANEL_SEND_OVERFLOW
        } else {
            accepted
        }
    }

    pub fn next_game_frame(&self, out: &mut [u8]) -> isize {
        let mut state = self.lock();
        state.attach();
        let Some(event) = state.to_game.front() else {
            return 0;
        };
        let Ok(frame) = event.encode_frame() else {
            state.to_game.pop_front();
            state.overflow.malformed_frames += 1;
            return 0;
        };
        if frame.len() > out.len() {
            return -isize::try_from(frame.len()).unwrap_or(isize::MAX);
        }
        out[..frame.len()].copy_from_slice(&frame);
        state.to_game.pop_front();
        isize::try_from(frame.len()).unwrap_or(isize::MAX)
    }
}

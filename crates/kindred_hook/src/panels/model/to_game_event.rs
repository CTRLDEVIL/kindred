use kindred_panel_wire::{FrameError, Hello, Invoke, PanelOpen, ToGame, encode_frame_to_vec};

use crate::panels::PanelValue;

#[derive(Debug, Clone, PartialEq)]
pub struct PanelInvoke {
    pub request_id: u32,
    pub item_id: u32,
    pub value: PanelValue,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToGameEvent {
    Hello,
    Invoke(PanelInvoke),
    PanelOpen(bool),
}

impl ToGameEvent {
    pub fn encode_frame(&self) -> Result<Vec<u8>, FrameError> {
        match self {
            Self::Hello => encode_frame_to_vec(&ToGame::Hello(Hello::CURRENT)),
            Self::Invoke(invoke) => encode_frame_to_vec(&ToGame::Invoke(Invoke {
                request_id: invoke.request_id,
                item_id: invoke.item_id,
                value: invoke.value.as_wire(),
            })),
            Self::PanelOpen(open) => encode_frame_to_vec(&ToGame::PanelOpen(PanelOpen(*open))),
        }
    }
}

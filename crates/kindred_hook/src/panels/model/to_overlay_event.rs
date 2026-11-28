use kindred_panel_wire::ToOverlay;

use crate::panels::{PanelSchema, PanelValue};

#[derive(Debug, Clone, PartialEq)]
pub struct PanelReply {
    pub request_id: u32,
    pub ok: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ToOverlayEvent {
    Schema(PanelSchema),
    Values(Vec<(u32, PanelValue)>),
    ListEntries {
        item_id: u32,
        entries: Vec<(u32, String)>,
    },
    Reply(PanelReply),
}

impl ToOverlayEvent {
    pub fn from_wire(message: &ToOverlay<'_>) -> Result<Self, u16> {
        Ok(match message {
            ToOverlay::Schema(schema) => Self::Schema(PanelSchema::from_wire(schema)?),
            ToOverlay::Values(values) => Self::Values(
                values
                    .0
                    .iter()
                    .map(|(id, value)| (*id, PanelValue::from_wire(value)))
                    .collect(),
            ),
            ToOverlay::ListEntries(list) => Self::ListEntries {
                item_id: list.item_id,
                entries: list
                    .entries
                    .iter()
                    .map(|(id, label)| (*id, (*label).to_owned()))
                    .collect(),
            },
            ToOverlay::Reply(reply) => Self::Reply(PanelReply {
                request_id: reply.request_id,
                ok: reply.ok,
                message: reply.message.to_owned(),
            }),
        })
    }
}

use serde::{Deserialize, Serialize};

pub const MAX_SESSION_SLOTS: u8 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionRules {
    pub mode: u8,
    pub max_players: u8,
    pub map: u8,
}

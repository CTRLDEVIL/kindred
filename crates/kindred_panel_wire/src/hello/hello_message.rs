use serde::{Deserialize, Serialize};

use super::PROTOCOL_VERSION;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hello {
    pub protocol: u16,
}

impl Hello {
    pub const CURRENT: Self = Self {
        protocol: PROTOCOL_VERSION,
    };
}

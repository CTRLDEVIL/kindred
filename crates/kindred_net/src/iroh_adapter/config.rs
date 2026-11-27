use kindred_wire::{GameMessage, InvitePrefixes};

use crate::iroh_adapter::LOCAL_LOOKUP_PORT;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IrohConfig {
    pub alpn: &'static [u8],
    pub invite_prefixes: InvitePrefixes,
    pub use_relays_and_lookup: bool,
    pub local_lookup_port: u16,
}

impl IrohConfig {
    pub fn for_game<M: GameMessage>() -> Self {
        Self {
            alpn: M::ALPN,
            invite_prefixes: M::INVITE_PREFIXES,
            use_relays_and_lookup: true,
            local_lookup_port: LOCAL_LOOKUP_PORT,
        }
    }
}

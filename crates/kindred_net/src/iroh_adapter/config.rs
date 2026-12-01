use kindred_wire::{GameMessage, InvitePrefixes};

use crate::iroh_adapter::LOCAL_LOOKUP_PORT;

/// `own_relay_url` names a relay server the app runs itself. With one set, that relay starts as the only
/// relay and the official relays join only as its backup; without one, the endpoint uses the official relays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IrohConfig {
    pub alpn: &'static [u8],
    pub invite_prefixes: InvitePrefixes,
    pub use_relays_and_lookup: bool,
    pub local_lookup_port: u16,
    pub own_relay_url: Option<&'static str>,
}

impl IrohConfig {
    pub fn for_game<M: GameMessage>() -> Self {
        Self {
            alpn: M::ALPN,
            invite_prefixes: M::INVITE_PREFIXES,
            use_relays_and_lookup: true,
            local_lookup_port: LOCAL_LOOKUP_PORT,
            own_relay_url: None,
        }
    }
}

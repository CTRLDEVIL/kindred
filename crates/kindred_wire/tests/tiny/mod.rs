use kindred_wire::{EnvPrefixes, GameMessage, InvitePrefixes, LinkPayload, Reject, WireError};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Tiny {
    Link(Reject),
    Blob(Vec<u8>),
    Forbidden,
}

impl GameMessage for Tiny {
    const PROTOCOL_VERSION: u16 = 1;
    const MAX_PLAYERS: u8 = 2;
    const ALPN: &'static [u8] = b"tiny/1";
    const ENV_PREFIXES: EnvPrefixes = EnvPrefixes {
        current: "TINY_",
        legacy: "OLD_TINY_",
    };
    const INVITE_PREFIXES: InvitePrefixes = InvitePrefixes {
        key: "tiny2",
        address: "tiny1",
    };

    fn from_link(payload: LinkPayload) -> Self {
        match payload {
            LinkPayload::Reject(reject) => Tiny::Link(reject),
            _ => Tiny::Forbidden,
        }
    }

    fn into_link(self) -> Result<LinkPayload, Self> {
        match self {
            Tiny::Link(reject) => Ok(LinkPayload::Reject(reject)),
            other => Err(other),
        }
    }

    fn is_relayed(&self) -> bool {
        matches!(self, Tiny::Blob(_))
    }

    fn is_latest_wins(&self) -> bool {
        false
    }

    fn ordered_tick(&self) -> Option<u32> {
        None
    }

    fn validate(&self) -> Result<(), WireError> {
        match self {
            Tiny::Forbidden => Err(WireError::OutOfRange { field: "kind" }),
            _ => Ok(()),
        }
    }
}

mod build_gate;
mod codec;
mod env_names;
mod envelope;
mod error;
mod game_message;
mod game_readiness;
mod invite_prefixes;
mod link;
mod lobby;
mod session_rules;

pub use build_gate::BuildGate;
pub use codec::{decode, decode_ignoring_trailing, encode};
pub use env_names::{EnvPrefixes, EnvRead, old_name_note};
pub use envelope::{
    ADDRESSED_TO_BITMASK, ADDRESSED_TO_EVERYONE, ENVELOPE_BYTES, Envelope, MAX_ENVELOPE_BYTES,
    Target, decode_enveloped, decode_enveloped_ignoring_trailing, encode_enveloped,
    frame_enveloped,
};
pub use error::WireError;
pub use game_message::GameMessage;
pub use game_readiness::GameReadiness;
pub use invite_prefixes::InvitePrefixes;
pub use link::{
    GamePresence, Hello, LinkPayload, Member, MemberPing, Ping, Pong, Reject, RejectReason, Welcome,
};
pub use lobby::{
    LOBBY_MODE_CONTINUE, LOBBY_MODE_NEW_GAME, LobbyCharacter, LobbyMessage, LobbyPayload,
    LobbyReady, LobbySave, LobbyStart, MAX_LOBBY_SLOT,
};
pub use session_rules::{MAX_SESSION_SLOTS, SessionRules};

pub const MAX_MESSAGE_BYTES: usize = 512;
pub const MAX_FRAME_BYTES: usize = MAX_MESSAGE_BYTES + MAX_ENVELOPE_BYTES;

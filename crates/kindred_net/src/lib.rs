mod bridge;
mod datagram;
#[cfg(feature = "iroh")]
mod iroh_adapter;
pub mod link_traffic;
mod local_link;
mod loopback;
mod progress;
mod session;
mod transport;

#[cfg(feature = "iroh")]
pub use bridge::iroh_factory;
pub use bridge::{
    BRIDGE_PUMP_INTERVAL, BackgroundBridge, Bridge, BridgeConfig, BridgeGame, ConnectionState,
    LinkStatus, MemberStatus, TransportFactory, loopback_factory,
};
pub use datagram::{
    FRAGMENT_DATA_BYTES, FRAGMENT_HEADER_BYTES, FragmentingTransport, MAX_DATAGRAM_BYTES,
    MAX_FRAGMENTS, MAX_PENDING_DATAGRAMS, REASSEMBLY_TIMEOUT, Reassembler,
};
#[cfg(feature = "iroh")]
pub use iroh_adapter::{
    BACKUP_RELAY_DISCOVERY_WINDOW, HomeRelay, IrohConfig, IrohTransport, LOCAL_LOOKUP_PORT,
    OUR_RELAY_ANSWER_WAIT, OUR_RELAY_DOWN_GRACE, RelayPolicy, RelayStep, backup_relays,
    invite_reads, own_relay_only_map, relay_label,
};
pub use local_link::{
    LINK_ADDRESS, LINK_GAME_PEER, LINK_INVITE_PREFIX, LINK_LAUNCHER_PEER, LINK_VERSION,
    LocalLinkTransport,
};
pub use loopback::{LoopbackNetwork, LoopbackTransport};
pub use progress::{
    AddressKind, AddressReach, LinkProgress, LookupMeans, PathRoute, ProgressBoard, ProgressEntry,
    ProgressSink, RelayChoice,
};
pub use session::{
    HANDSHAKE_TIMEOUT, KEEPALIVE_INTERVAL, LeaveReason, MEMBER_PING_LIST_INTERVAL, PEER_TIMEOUT,
    PingCounts, REFUSAL_LINGER, Role, Session, SessionConfig, SessionEvent,
};
pub use transport::{
    Channel, DisconnectReason, Invite, LinkStats, MAX_INVITE_BYTES, MAX_PAYLOAD_BYTES, NetError,
    PeerId, Transport, TransportEvent,
};

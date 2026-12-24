mod background;
mod factory;
mod game_side;
mod remote_side;
mod state;
mod status;

pub use background::{BRIDGE_PUMP_INTERVAL, BackgroundBridge};
#[cfg(feature = "iroh")]
pub use factory::iroh_factory;
pub use factory::{TransportFactory, loopback_factory};
pub use state::{Bridge, BridgeConfig, BridgeGame};
pub use status::{ConnectionState, LinkStatus, MemberStatus};

use state::Partner;

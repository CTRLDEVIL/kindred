mod ping_board;
mod ping_rate;
mod press_edge;
mod target_pick;
mod world_ping;

pub use ping_board::PingBoard;
pub use ping_rate::PingRateLimit;
pub use press_edge::PressEdge;
pub use target_pick::{PickedTarget, PingCandidate, pick_ping_target, point_ahead};
pub use world_ping::{WorldPing, ping_label, ping_point_is_sane, ping_slot_colour};

pub const PING_LIFETIME_MS: u64 = 6_000;
pub const PING_FADE_OUT_MS: u64 = 1_000;
pub const MOST_PINGS_ALIVE_PER_PLAYER: usize = 3;
pub const PING_MIN_GAP_MS: u64 = 500;
pub const PING_PICK_RADIUS_SCREEN_HEIGHT_FRACTION: f32 = 0.2;
pub const PING_POINT_AHEAD_METRES: f32 = 15.0;
pub const PING_COORDINATE_LIMIT: f32 = 100_000.0;
pub const PING_SLOT_COLOURS: [[f32; 3]; 4] = [
    [1.0, 0.82, 0.2],
    [0.35, 0.85, 1.0],
    [1.0, 0.45, 0.55],
    [0.55, 1.0, 0.5],
];

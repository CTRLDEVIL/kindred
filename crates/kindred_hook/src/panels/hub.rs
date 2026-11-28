mod global;
mod hub_state;
mod overflow_counts;
mod panel_hub;
mod stream;

pub use global::panel_hub;
pub use overflow_counts::OverflowCounts;
pub use panel_hub::PanelHub;

use kindred_panel_wire::{FRAME_HEADER_BYTES, MAX_FRAME_PAYLOAD_BYTES};

pub const PANEL_QUEUE_CAPACITY: usize = 256;
pub const PANEL_INBOUND_BYTES_CAPACITY: usize = 2 * (FRAME_HEADER_BYTES + MAX_FRAME_PAYLOAD_BYTES);
pub const PANEL_SEND_BAD_POINTER: i32 = -1;
pub const PANEL_SEND_OVERFLOW: i32 = -2;
pub const PANEL_SEND_MALFORMED: i32 = -3;
pub const PANEL_RECV_BAD_POINTER: isize = isize::MIN;

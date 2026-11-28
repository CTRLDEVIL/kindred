mod decode;
mod encode;
mod frame_error;

pub use decode::*;
pub use encode::*;
pub use frame_error::*;

pub const FRAME_HEADER_BYTES: usize = 4;
pub const MAX_FRAME_PAYLOAD_BYTES: usize = 64 * 1024;

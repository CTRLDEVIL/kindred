mod embed;
mod parse;

pub use embed::marker_bytes;
pub use parse::{HookMarker, read_hook_marker};

pub const HOOK_MARKER_PREFIX: &str = "KINDRED-HOOK\0";

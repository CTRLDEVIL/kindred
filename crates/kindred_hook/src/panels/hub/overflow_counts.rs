#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OverflowCounts {
    pub to_overlay: u64,
    pub to_game: u64,
    pub inbound_bytes: u64,
    pub malformed_frames: u64,
}

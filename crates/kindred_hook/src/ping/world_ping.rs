use crate::ping::{PING_COORDINATE_LIMIT, PING_FADE_OUT_MS, PING_LIFETIME_MS, PING_SLOT_COLOURS};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorldPing<Id> {
    pub owner: u8,
    pub point: [f32; 3],
    pub target: Option<Id>,
    pub born_ms: u64,
}

impl<Id> WorldPing<Id> {
    pub fn age_ms(&self, now_ms: u64) -> u64 {
        now_ms.saturating_sub(self.born_ms)
    }

    pub fn is_alive(&self, now_ms: u64) -> bool {
        self.age_ms(now_ms) < PING_LIFETIME_MS
    }

    pub fn alpha(&self, now_ms: u64) -> f32 {
        let left_ms = PING_LIFETIME_MS.saturating_sub(self.age_ms(now_ms));
        (left_ms as f32 / PING_FADE_OUT_MS as f32).clamp(0.0, 1.0)
    }
}

pub fn ping_point_is_sane(point: [f32; 3]) -> bool {
    point
        .iter()
        .all(|axis| axis.is_finite() && axis.abs() <= PING_COORDINATE_LIMIT)
}

pub fn ping_slot_colour(slot: u8) -> [f32; 3] {
    PING_SLOT_COLOURS[usize::from(slot) % PING_SLOT_COLOURS.len()]
}

pub fn ping_label(name: &str, distance: f32) -> String {
    format!("{name} \u{b7} {distance:.0} m")
}

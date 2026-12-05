use std::collections::BTreeMap;

use crate::ping::PING_MIN_GAP_MS;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PingRateLimit {
    last_allowed_ms: BTreeMap<u8, u64>,
}

impl PingRateLimit {
    pub const fn new() -> Self {
        Self {
            last_allowed_ms: BTreeMap::new(),
        }
    }

    pub fn allow(&mut self, owner: u8, now_ms: u64) -> bool {
        let too_soon = self
            .last_allowed_ms
            .get(&owner)
            .is_some_and(|last| now_ms.saturating_sub(*last) < PING_MIN_GAP_MS);
        if !too_soon {
            self.last_allowed_ms.insert(owner, now_ms);
        }
        !too_soon
    }
}

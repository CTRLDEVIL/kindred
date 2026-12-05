use std::sync::Arc;

use iroh::{RelayConfig, RelayMap, RelayMode, RelayUrl};

pub fn own_relay_only_map(own: &RelayUrl) -> RelayMap {
    let map = RelayMap::empty();
    map.insert(own.clone(), RelayConfig::new(own.clone(), None).into());
    map
}

pub fn backup_relays() -> Vec<Arc<RelayConfig>> {
    RelayMode::Default.relay_map().relays()
}

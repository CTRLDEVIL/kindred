use std::collections::HashMap;
use std::time::Instant;

use crate::datagram::fragment::parse;
use crate::datagram::{MAX_PENDING_DATAGRAMS, REASSEMBLY_TIMEOUT};
use crate::transport::PeerId;

struct Pending {
    started: Instant,
    parts: Vec<Option<Vec<u8>>>,
    received: usize,
}

/// Puts datagram fragments back together. An incomplete datagram is dropped once it is
/// `REASSEMBLY_TIMEOUT` old, or when too many are pending, because an unreliable channel never resends.
#[derive(Default)]
pub struct Reassembler {
    pending: HashMap<(PeerId, u16), Pending>,
}

impl Reassembler {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, now: Instant, from: PeerId, frame: &[u8]) -> Option<Vec<u8>> {
        let fragment = parse(frame)?;
        if fragment.count == 1 {
            return Some(fragment.data.to_vec());
        }
        let key = (from, fragment.id);
        if !self.pending.contains_key(&key) && self.pending.len() >= MAX_PENDING_DATAGRAMS {
            self.evict_oldest();
        }
        let pending = self.pending.entry(key).or_insert_with(|| Pending {
            started: now,
            parts: vec![None; usize::from(fragment.count)],
            received: 0,
        });
        if pending.parts.len() != usize::from(fragment.count) {
            self.pending.remove(&key);
            return None;
        }
        let slot = &mut pending.parts[usize::from(fragment.index)];
        if slot.is_none() {
            *slot = Some(fragment.data.to_vec());
            pending.received += 1;
        }
        if pending.received < pending.parts.len() {
            return None;
        }
        let done = self.pending.remove(&key)?;
        Some(done.parts.into_iter().flatten().flatten().collect())
    }

    pub fn expire(&mut self, now: Instant) {
        self.pending
            .retain(|_, pending| now.duration_since(pending.started) < REASSEMBLY_TIMEOUT);
    }

    pub fn forget_peer(&mut self, peer: PeerId) {
        self.pending.retain(|(from, _), _| *from != peer);
    }

    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    fn evict_oldest(&mut self) {
        let oldest = self
            .pending
            .iter()
            .min_by_key(|(_, pending)| pending.started)
            .map(|(key, _)| *key);
        if let Some(key) = oldest {
            self.pending.remove(&key);
        }
    }
}

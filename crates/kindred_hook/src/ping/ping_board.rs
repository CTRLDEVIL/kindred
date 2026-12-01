use crate::ping::{MOST_PINGS_ALIVE_PER_PLAYER, WorldPing};

#[derive(Debug, Clone, PartialEq)]
pub struct PingBoard<Id> {
    pings: Vec<WorldPing<Id>>,
}

impl<Id> Default for PingBoard<Id> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Id> PingBoard<Id> {
    pub const fn new() -> Self {
        Self { pings: Vec::new() }
    }
}

impl<Id: Copy + PartialEq> PingBoard<Id> {
    pub fn add(&mut self, ping: WorldPing<Id>) {
        self.pings.push(ping);
        while self.pings_of(ping.owner) > MOST_PINGS_ALIVE_PER_PLAYER {
            let oldest = self
                .pings
                .iter()
                .position(|held| held.owner == ping.owner)
                .expect("the owner has a ping on the board");
            self.pings.remove(oldest);
        }
    }

    pub fn expire(&mut self, now_ms: u64) {
        self.pings.retain(|ping| ping.is_alive(now_ms));
    }

    pub fn clear(&mut self) {
        self.pings.clear();
    }

    pub fn pings_of(&self, owner: u8) -> usize {
        self.pings.iter().filter(|ping| ping.owner == owner).count()
    }

    pub fn alive(&self, now_ms: u64) -> impl Iterator<Item = &WorldPing<Id>> {
        self.pings.iter().filter(move |ping| ping.is_alive(now_ms))
    }

    pub fn follow_targets(&mut self, position_of: impl Fn(Id) -> Option<[f32; 3]>) {
        for ping in &mut self.pings {
            if let Some(point) = ping.target.and_then(&position_of) {
                ping.point = point;
            }
        }
    }
}

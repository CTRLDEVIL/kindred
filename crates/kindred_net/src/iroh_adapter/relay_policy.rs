use std::time::Duration;

use crate::iroh_adapter::{
    BACKUP_RELAY_DISCOVERY_WINDOW, OUR_RELAY_ANSWER_WAIT, OUR_RELAY_DOWN_GRACE,
};
use crate::progress::RelayChoice;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HomeRelay {
    NotChosenYet,
    Ours { connected: bool },
    Backup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RelayStep {
    AddBackups(RelayChoice),
    RemoveBackups(RelayChoice),
    KeepBackups(RelayChoice),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    WaitingForOurs,
    FindingAddresses { since: Duration },
    OursHome { backups_in_map: bool },
    FellBack,
}

/// Decides when the official relays join or leave the relay map, so that the app's own relay is the home relay
/// for as long as it works. `now` is the time since the endpoint bound.
#[derive(Debug)]
pub struct RelayPolicy {
    phase: Phase,
    ours_down_since: Option<Duration>,
}

impl Default for RelayPolicy {
    fn default() -> Self {
        Self {
            phase: Phase::WaitingForOurs,
            ours_down_since: None,
        }
    }
}

impl RelayPolicy {
    pub fn observe(&mut self, now: Duration, home: HomeRelay) -> Option<RelayStep> {
        match home {
            HomeRelay::Ours { connected: false } => {
                self.ours_down_since.get_or_insert(now);
            }
            HomeRelay::Ours { connected: true } => self.ours_down_since = None,
            HomeRelay::NotChosenYet | HomeRelay::Backup => {}
        }
        match self.phase {
            Phase::WaitingForOurs => self.wait_for_ours(now, home),
            Phase::FindingAddresses { since } => self.find_addresses(now, home, since),
            Phase::OursHome { backups_in_map } => self.keep_ours_home(now, home, backups_in_map),
            Phase::FellBack => None,
        }
    }

    fn wait_for_ours(&mut self, now: Duration, home: HomeRelay) -> Option<RelayStep> {
        if home == (HomeRelay::Ours { connected: true }) {
            self.phase = Phase::FindingAddresses { since: now };
            return Some(RelayStep::AddBackups(RelayChoice::OursAnswered {
                after: now,
            }));
        }
        if now >= OUR_RELAY_ANSWER_WAIT {
            self.phase = Phase::FellBack;
            return Some(RelayStep::AddBackups(RelayChoice::OursSilent {
                waited: now,
            }));
        }
        None
    }

    fn find_addresses(
        &mut self,
        now: Duration,
        home: HomeRelay,
        since: Duration,
    ) -> Option<RelayStep> {
        if let Some(down_for) = self.ours_down_for(now)
            && down_for >= OUR_RELAY_DOWN_GRACE
        {
            self.phase = Phase::FellBack;
            return Some(RelayStep::KeepBackups(RelayChoice::OursFailedMidSession {
                down_for,
            }));
        }
        if now.saturating_sub(since) < BACKUP_RELAY_DISCOVERY_WINDOW {
            return None;
        }
        // The official relays stayed in the map only to find public addresses; a home that flipped to one of
        // them while ours is up is taken back.
        let flipped = home == HomeRelay::Backup && self.ours_down_since.is_none();
        self.phase = Phase::OursHome {
            backups_in_map: !flipped,
        };
        flipped.then_some(RelayStep::RemoveBackups(RelayChoice::OursKeptHome))
    }

    fn keep_ours_home(
        &mut self,
        now: Duration,
        home: HomeRelay,
        backups_in_map: bool,
    ) -> Option<RelayStep> {
        if let Some(down_for) = self.ours_down_for(now)
            && down_for >= OUR_RELAY_DOWN_GRACE
        {
            self.phase = Phase::FellBack;
            let choice = RelayChoice::OursFailedMidSession { down_for };
            return Some(if backups_in_map {
                RelayStep::KeepBackups(choice)
            } else {
                RelayStep::AddBackups(choice)
            });
        }
        if home == HomeRelay::Backup && backups_in_map && self.ours_down_since.is_none() {
            self.phase = Phase::OursHome {
                backups_in_map: false,
            };
            return Some(RelayStep::RemoveBackups(RelayChoice::OursKeptHome));
        }
        None
    }

    fn ours_down_for(&self, now: Duration) -> Option<Duration> {
        self.ours_down_since.map(|since| now.saturating_sub(since))
    }
}

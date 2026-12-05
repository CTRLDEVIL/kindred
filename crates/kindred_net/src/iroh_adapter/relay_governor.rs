use std::sync::Arc;
use std::time::Instant;

use iroh::endpoint::RelayStatus;
use iroh::{Endpoint, RelayUrl, Watcher};
use tokio::time::interval;

use crate::iroh_adapter::RELAY_POLICY_RECHECK_INTERVAL;
use crate::iroh_adapter::relay_map::backup_relays;
use crate::iroh_adapter::relay_notes::RelayNotes;
use crate::iroh_adapter::relay_policy::{HomeRelay, RelayPolicy, RelayStep};
use crate::progress::{AddressKind, AddressReach, LinkProgress};

pub(super) async fn govern_relays(endpoint: Endpoint, own: RelayUrl, notes: Arc<RelayNotes>) {
    // Runs until the endpoint closes.
    let closed = endpoint.closed();
    closed.run_until(drive_policy(endpoint, own, notes)).await;
}

async fn drive_policy(endpoint: Endpoint, own: RelayUrl, notes: Arc<RelayNotes>) {
    let bound_at = Instant::now();
    let mut policy = RelayPolicy::default();
    let mut relays = endpoint.home_relay_status();
    let mut ticks = interval(RELAY_POLICY_RECHECK_INTERVAL);
    loop {
        let home = home_relay_of(&relays.get(), &own);
        if let Some(step) = policy.observe(bound_at.elapsed(), home) {
            apply_step(&endpoint, &notes, step).await;
        }
        tokio::select! {
            changed = relays.updated() => if changed.is_err() { return },
            _ = ticks.tick() => {}
        }
    }
}

fn home_relay_of(statuses: &[RelayStatus], own: &RelayUrl) -> HomeRelay {
    match statuses.first() {
        None => HomeRelay::NotChosenYet,
        Some(status) if status.url() == own => HomeRelay::Ours {
            connected: status.is_connected(),
        },
        Some(_) => HomeRelay::Backup,
    }
}

async fn apply_step(endpoint: &Endpoint, notes: &RelayNotes, step: RelayStep) {
    let choice = match step {
        RelayStep::AddBackups(choice) => {
            for config in backup_relays() {
                endpoint.insert_relay(config.url.clone(), config).await;
            }
            choice
        }
        RelayStep::RemoveBackups(choice) => {
            keep_public_addresses(endpoint).await;
            for config in backup_relays() {
                endpoint.remove_relay(&config.url).await;
            }
            choice
        }
        RelayStep::KeepBackups(choice) => choice,
    };
    notes.note(LinkProgress::RelayDecided(choice));
}

async fn keep_public_addresses(endpoint: &Endpoint) {
    // Address discovery needs the official relays; the addresses it found stay as configured ones.
    let found = endpoint.watch_addr().get();
    for ip in found.ip_addrs() {
        if AddressKind::of(ip.ip()).reach == AddressReach::Public {
            endpoint.add_external_addr(*ip).await;
        }
    }
}

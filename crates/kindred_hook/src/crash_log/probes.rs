use std::panic;
use std::sync::Mutex;

use crate::crash_report::{CrashFacts, CrashProbe};

use super::handlers::read_word;

static PROBES: Mutex<Vec<CrashProbe>> = Mutex::new(Vec::new());

/// Adds a game's probe to every crash report from now on: its lines come after the thread line
/// and before the stack.
pub fn register_probe(probe: CrashProbe) {
    if let Ok(mut probes) = PROBES.lock() {
        probes.push(probe);
    }
}

pub(super) fn probe_lines(facts: &CrashFacts) -> Vec<String> {
    // A crash while a probe is being registered must not wait on the lock.
    let Ok(probes) = PROBES.try_lock() else {
        return Vec::new();
    };
    let mut lines = Vec::new();
    for probe in probes.iter() {
        if let Ok(found) = panic::catch_unwind(|| probe(facts, &read_word)) {
            lines.extend(found);
        }
    }
    lines
}

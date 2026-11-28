use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::game_search::{SEARCH_BUDGET_SECONDS, SEARCH_MAX_DEPTH, SEARCH_MAX_FOUND};

const SKIPPED_DIR_NAMES: [&str; 12] = [
    "$Recycle.Bin",
    "System Volume Information",
    "Windows",
    "WinSxS",
    "node_modules",
    "proc",
    "sys",
    "dev",
    "snap",
    "compatdata",
    "shadercache",
    "lost+found",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SearchLimits {
    pub budget: Duration,
    pub max_depth: usize,
    pub max_found: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SearchOutcome {
    pub found: Vec<PathBuf>,
    pub ran_out_of_time: bool,
    pub cancelled: bool,
}

impl Default for SearchLimits {
    fn default() -> Self {
        Self {
            budget: Duration::from_secs(SEARCH_BUDGET_SECONDS),
            max_depth: SEARCH_MAX_DEPTH,
            max_found: SEARCH_MAX_FOUND,
        }
    }
}

pub fn search_for_game(
    roots: &[PathBuf],
    markers: &[&str],
    limits: SearchLimits,
    cancel: &AtomicBool,
) -> SearchOutcome {
    let started = Instant::now();
    let mut outcome = SearchOutcome::default();
    if markers.is_empty() {
        return outcome;
    }
    let mut visited: HashSet<PathBuf> = HashSet::new();
    for root in roots {
        let mut queue: VecDeque<(PathBuf, usize)> = VecDeque::from([(root.clone(), 0)]);
        while let Some((dir, depth)) = queue.pop_front() {
            if cancel.load(Ordering::Relaxed) {
                outcome.cancelled = true;
                return outcome;
            }
            if started.elapsed() >= limits.budget {
                outcome.ran_out_of_time = true;
                return outcome;
            }
            if !visited.insert(dir.clone()) {
                continue;
            }
            if holds_a_marker(&dir, markers) {
                if !outcome.found.contains(&dir) {
                    outcome.found.push(dir);
                }
                if outcome.found.len() >= limits.max_found {
                    return outcome;
                }
                continue;
            }
            if depth >= limits.max_depth {
                continue;
            }
            queue.extend(subdirs_worth_entering(&dir).map(|sub| (sub, depth + 1)));
        }
    }
    outcome
}

fn holds_a_marker(dir: &Path, markers: &[&str]) -> bool {
    markers.iter().any(|marker| dir.join(marker).is_file())
}

fn subdirs_worth_entering(dir: &Path) -> impl Iterator<Item = PathBuf> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            !name.starts_with('.')
                && !SKIPPED_DIR_NAMES
                    .iter()
                    .any(|skipped| skipped.eq_ignore_ascii_case(&name))
        })
        .map(|entry| entry.path())
}

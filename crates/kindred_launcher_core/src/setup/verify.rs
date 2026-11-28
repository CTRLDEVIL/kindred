use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::prerequisites::is_safe_relative;
use crate::setup::{
    HASH_PROGRESS_INTERVAL_BYTES, HashCache, MAX_REPORTED_PROBLEMS, Reporter, SetupError,
    VerifySpec,
};

const HASHING_STAGE_ID: &str = "hashing";
const BYTES_UNIT: &str = "bytes";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VerifyReport {
    pub missing: Vec<String>,
    pub wrong_size: Vec<String>,
    pub wrong_hash: Vec<String>,
}

impl VerifyReport {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.wrong_size.is_empty() && self.wrong_hash.is_empty()
    }

    pub fn summary(&self, version: &str) -> String {
        let mut parts = Vec::new();
        for (what, paths) in [
            ("missing", &self.missing),
            ("wrong size", &self.wrong_size),
            ("changed", &self.wrong_hash),
        ] {
            if paths.is_empty() {
                continue;
            }
            let shown: Vec<&str> = paths
                .iter()
                .take(MAX_REPORTED_PROBLEMS)
                .map(String::as_str)
                .collect();
            let more = paths.len().saturating_sub(MAX_REPORTED_PROBLEMS);
            let tail = if more > 0 {
                format!(" and {more} more")
            } else {
                String::new()
            };
            parts.push(format!(
                "{} {what}: {}{tail}",
                paths.len(),
                shown.join(", ")
            ));
        }
        format!("not game version {version}: {}", parts.join("; "))
    }
}

pub fn verify_game_files(
    spec: &VerifySpec,
    game_dir: &Path,
    cache_path: &Path,
    cancel: &AtomicBool,
    reporter: &Reporter,
) -> Result<VerifyReport, SetupError> {
    for file in &spec.files {
        if !is_safe_relative(&file.path) {
            return Err(SetupError::bad_step(
                &spec.id,
                "a file path escapes the game folder",
            ));
        }
    }
    reporter.stage(
        HASHING_STAGE_ID,
        &format!("Checking game files (version {})", spec.version),
    );
    let total: u64 = spec
        .files
        .iter()
        .filter(|file| file.sha256.is_some())
        .map(|file| file.size)
        .sum();
    let mut cache = HashCache::load(cache_path);
    let mut report = VerifyReport::default();
    let mut done: u64 = 0;
    let mut reported: u64 = 0;
    let mut outcome = Ok(());
    for file in &spec.files {
        if cancel.load(Ordering::Relaxed) {
            outcome = Err(SetupError::Cancelled);
            break;
        }
        let path = game_dir.join(&file.path);
        let Ok(metadata) = std::fs::metadata(&path) else {
            report.missing.push(file.path.clone());
            continue;
        };
        if metadata.len() != file.size {
            report.wrong_size.push(file.path.clone());
            continue;
        }
        let Some(expected) = &file.sha256 else {
            continue;
        };
        let hashed = cache.sha256_of(&path, cancel, &mut |bytes| {
            done += bytes;
            if done - reported >= HASH_PROGRESS_INTERVAL_BYTES {
                reported = done;
                reporter.progress(Some(HASHING_STAGE_ID), done, Some(total), BYTES_UNIT);
            }
        });
        match hashed {
            Ok(actual) if actual.eq_ignore_ascii_case(expected) => {}
            Ok(_) => report.wrong_hash.push(file.path.clone()),
            Err(error) => {
                outcome = Err(error);
                break;
            }
        }
    }
    let _ = cache.save(cache_path);
    outcome?;
    reporter.progress(Some(HASHING_STAGE_ID), total, Some(total), BYTES_UNIT);
    Ok(report)
}

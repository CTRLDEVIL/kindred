use std::path::{Path, PathBuf};

use crate::prerequisites::{Prerequisite, RECORD_SUFFIX, STATE_DIR_NAME};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Installed,
    NotInstalled,
}

pub fn status(prerequisite: &Prerequisite, base_dir: &Path) -> Status {
    let recorded = std::fs::read_to_string(record_path(prerequisite, base_dir)).ok();
    let hash_matches = recorded.is_some_and(|text| {
        text.trim()
            .eq_ignore_ascii_case(&prerequisite.artifact.pinned_sha256())
    });
    let files_present = prerequisite
        .artifact
        .destinations()
        .iter()
        .all(|destination| base_dir.join(destination).is_file());
    if hash_matches && files_present {
        Status::Installed
    } else {
        Status::NotInstalled
    }
}

pub(super) fn record_path(prerequisite: &Prerequisite, base_dir: &Path) -> PathBuf {
    state_dir(base_dir).join(format!("{}{RECORD_SUFFIX}", prerequisite.id))
}

pub(super) fn state_dir(base_dir: &Path) -> PathBuf {
    base_dir.join(STATE_DIR_NAME)
}

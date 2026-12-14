use std::path::{Path, PathBuf};

use crate::prerequisites::{Payload, Prerequisite, RECORD_SUFFIX, STATE_DIR_NAME};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Installed,
    NotInstalled,
}

/// A single-file prerequisite with no install record is adopted when the file already at its
/// destination hashes to the pin (the user or the game put it there), and the record is written
/// so later checks skip the hash. A file that does not match is only read, never changed.
pub fn status(prerequisite: &Prerequisite, base_dir: &Path) -> Status {
    let files_present = prerequisite
        .artifact
        .destinations()
        .iter()
        .all(|destination| base_dir.join(destination).is_file());
    if !files_present {
        return Status::NotInstalled;
    }
    let installed = match std::fs::read_to_string(record_path(prerequisite, base_dir)) {
        Ok(recorded) => recorded
            .trim()
            .eq_ignore_ascii_case(&prerequisite.artifact.pinned_sha256()),
        Err(_) => adopt_matching_file(prerequisite, base_dir),
    };
    if installed {
        Status::Installed
    } else {
        Status::NotInstalled
    }
}

fn adopt_matching_file(prerequisite: &Prerequisite, base_dir: &Path) -> bool {
    let Payload::File { destination } = &prerequisite.artifact.payload else {
        return false;
    };
    let pinned = prerequisite.artifact.pinned_sha256();
    let matches = crate::install::sha256_file(&base_dir.join(destination))
        .is_ok_and(|actual| actual.eq_ignore_ascii_case(&pinned));
    if matches {
        // A record that cannot be written only costs a re-hash on the next check.
        let _ = std::fs::create_dir_all(state_dir(base_dir))
            .and_then(|()| std::fs::write(record_path(prerequisite, base_dir), &pinned));
    }
    matches
}

pub(super) fn record_path(prerequisite: &Prerequisite, base_dir: &Path) -> PathBuf {
    state_dir(base_dir).join(format!("{}{RECORD_SUFFIX}", prerequisite.id))
}

pub(super) fn state_dir(base_dir: &Path) -> PathBuf {
    base_dir.join(STATE_DIR_NAME)
}

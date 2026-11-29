use std::path::Path;

use crate::app_identity::AppIdentity;
use crate::update::{Manifest, SHORT_COMMIT_LENGTH};

const CARGO_TARGET_DIR_MARKERS: [&str; 2] = ["/target/", "\\target\\"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnBuild {
    pub commit: String,
    pub commit_time: u64,
}

pub fn own_build(app: &AppIdentity) -> OwnBuild {
    OwnBuild {
        commit: app.build_commit.to_owned(),
        commit_time: app.build_commit_time_text.parse().unwrap_or(0),
    }
}

pub fn is_newer(own: &OwnBuild, manifest: &Manifest) -> bool {
    if manifest.commit == own.commit {
        return false;
    }
    own.commit_time == 0 || manifest.commit_time > own.commit_time
}

pub fn runs_from_cargo_target_dir(exe: &Path) -> bool {
    let text = exe.to_string_lossy();
    CARGO_TARGET_DIR_MARKERS
        .iter()
        .any(|marker| text.contains(marker))
}

pub fn short_commit(commit: &str) -> &str {
    commit.get(..SHORT_COMMIT_LENGTH).unwrap_or(commit)
}

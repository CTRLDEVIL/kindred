use std::cmp::Ordering;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::app_identity::AppIdentity;
use crate::update::{Manifest, SHORT_COMMIT_LENGTH};

const CARGO_CACHE_TAG_FILE_NAME: &str = "CACHEDIR.TAG";
const CARGO_CACHE_TAG_SIGNATURE_LINE: &str = "Signature: 8a477f597d28d172789f06886806bc55";
const CARGO_TARGET_DIR_MARKERS: [&str; 2] = ["/target/", "\\target\\"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwnBuild {
    pub commit: String,
    pub commit_time: u64,
    pub installed_commit: Option<String>,
    pub version: Option<String>,
}

pub fn own_build(app: &AppIdentity) -> OwnBuild {
    OwnBuild {
        commit: app.build_commit.to_owned(),
        commit_time: app.build_commit_time_text.parse().unwrap_or(0),
        installed_commit: None,
        version: Some(
            app.build_inputs
                .version
                .map(str::trim)
                .unwrap_or_default()
                .to_owned(),
        )
        .filter(|version| !version.is_empty()),
    }
}

pub fn compare_build(own: &OwnBuild, manifest: &Manifest) -> Ordering {
    let versions_known = own.version.is_some() && manifest.version.is_some();
    if let (Some(own_version), Some(manifest_version)) = (&own.version, &manifest.version) {
        if own_version == manifest_version {
            return Ordering::Equal;
        }
        if manifest.commit == own.commit {
            return version_chunks(own_version).cmp(&version_chunks(manifest_version));
        }
    }
    if manifest.commit == own.commit {
        return Ordering::Equal;
    }
    if own.commit_time > manifest.commit_time {
        return Ordering::Greater;
    }
    let installed_by_this_launcher =
        !versions_known && own.installed_commit.as_ref() == Some(&manifest.commit);
    if installed_by_this_launcher {
        return Ordering::Equal;
    }
    if own.commit_time == 0 {
        return Ordering::Less;
    }
    own.commit_time.cmp(&manifest.commit_time)
}

pub fn is_newer(own: &OwnBuild, manifest: &Manifest) -> bool {
    compare_build(own, manifest).is_lt()
}

pub fn is_own_newer(own: &OwnBuild, manifest: &Manifest) -> bool {
    compare_build(own, manifest).is_gt()
}

pub fn version_is_later(candidate: &str, current: &str) -> bool {
    version_chunks(candidate) > version_chunks(current)
}

fn version_chunks(version: &str) -> Vec<(u64, String)> {
    let mut chunks = Vec::new();
    let mut rest = version;
    while !rest.is_empty() {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits > 0 {
            let (number, tail) = rest.split_at(digits);
            chunks.push((number.parse().unwrap_or(u64::MAX), String::new()));
            rest = tail;
        } else {
            let text_len = rest
                .chars()
                .take_while(|character| !character.is_ascii_digit())
                .map(char::len_utf8)
                .sum();
            let (text, tail) = rest.split_at(text_len);
            chunks.push((0, text.to_owned()));
            rest = tail;
        }
    }
    chunks
}

pub fn runs_from_cargo_target_dir(exe: &Path) -> bool {
    let text = exe.to_string_lossy();
    CARGO_TARGET_DIR_MARKERS
        .iter()
        .any(|marker| text.contains(marker))
        || exe.ancestors().skip(1).any(holds_cargo_cache_tag)
}

fn holds_cargo_cache_tag(dir: &Path) -> bool {
    let Ok(file) = std::fs::File::open(dir.join(CARGO_CACHE_TAG_FILE_NAME)) else {
        return false;
    };
    let mut first_line = String::new();
    BufReader::new(file).read_line(&mut first_line).is_ok()
        && first_line.trim_end() == CARGO_CACHE_TAG_SIGNATURE_LINE
}

pub fn short_commit(commit: &str) -> &str {
    commit.get(..SHORT_COMMIT_LENGTH).unwrap_or(commit)
}

pub fn own_build_name(app: &AppIdentity) -> String {
    match app.build_inputs.version.map(str::trim) {
        Some(version) if !version.is_empty() => version.to_owned(),
        _ => short_commit(app.build_commit).to_owned(),
    }
}

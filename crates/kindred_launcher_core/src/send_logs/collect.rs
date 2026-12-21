use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::send_logs::{
    ExtraPath, SEND_LOGS_WALK_MAX_DEPTH, binary_extension_reason, executable_magic_reason,
    secret_name_reason,
};

#[derive(Debug, Clone)]
pub struct Found {
    pub archive_name: String,
    pub path: PathBuf,
    pub len: u64,
    pub modified: SystemTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub label: String,
    pub reason: String,
}

pub fn walk_dir(
    root: &Path,
    prefix: &str,
    apply_name_rules: bool,
    exclude: &[PathBuf],
) -> (Vec<Found>, Vec<Skipped>) {
    let mut found = Vec::new();
    let mut skipped = Vec::new();
    walk_into(
        root,
        prefix,
        apply_name_rules,
        exclude,
        0,
        &mut found,
        &mut skipped,
    );
    (found, skipped)
}

fn walk_into(
    dir: &Path,
    label: &str,
    apply_name_rules: bool,
    exclude: &[PathBuf],
    depth: usize,
    found: &mut Vec<Found>,
    skipped: &mut Vec<Skipped>,
) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = read.filter_map(Result::ok).collect();
    entries.sort_by_key(std::fs::DirEntry::file_name);
    for entry in entries {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let entry_label = format!("{label}/{name}");
        if exclude.contains(&path) {
            continue;
        }
        let Ok(metadata) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.file_type().is_symlink() {
            skipped.push(skip(entry_label, "link"));
        } else if metadata.is_dir() {
            if depth >= SEND_LOGS_WALK_MAX_DEPTH {
                skipped.push(skip(entry_label, "too deep"));
            } else {
                walk_into(
                    &path,
                    &entry_label,
                    apply_name_rules,
                    exclude,
                    depth + 1,
                    found,
                    skipped,
                );
            }
        } else if metadata.is_file() {
            let reason = apply_name_rules
                .then(|| {
                    secret_name_reason(&name)
                        .or_else(|| binary_extension_reason(&name))
                        .or_else(|| executable_magic_reason(&path))
                })
                .flatten();
            match reason {
                Some(reason) => skipped.push(skip(entry_label, reason)),
                None => found.push(found_file(entry_label, path, &metadata)),
            }
        }
    }
}

pub fn expand_extra(extra: &ExtraPath, prefix: &str) -> (Vec<Found>, Vec<Skipped>) {
    if let Some(recursive_pattern) = &extra.recursive_pattern {
        let (all_found, mut skipped) = walk_dir(&extra.pattern, prefix, true, &[]);
        let mut matches: Vec<Found> = all_found
            .into_iter()
            .filter(|found| {
                found
                    .path
                    .file_name()
                    .map(|name| wildcard_match(recursive_pattern, &name.to_string_lossy()))
                    .unwrap_or(false)
            })
            .collect();
        matches.sort_by(|left, right| {
            right
                .modified
                .cmp(&left.modified)
                .then_with(|| left.archive_name.cmp(&right.archive_name))
        });
        if let Some(newest) = extra.newest {
            for older in matches.split_off(newest.min(matches.len())) {
                skipped.push(skip(older.archive_name, "older than the newest"));
            }
        }
        return (matches, skipped);
    }
    let pattern = &extra.pattern;
    let Some(file_pattern) = pattern.file_name().map(|name| name.to_string_lossy()) else {
        return (Vec::new(), Vec::new());
    };
    let label = format!("{prefix}/{file_pattern}");
    if !file_pattern.contains('*') {
        return expand_plain_extra(pattern, &label);
    }
    let Some(parent) = pattern.parent() else {
        return (Vec::new(), Vec::new());
    };
    let Ok(read) = std::fs::read_dir(parent) else {
        return (Vec::new(), Vec::new());
    };
    let mut matches: Vec<Found> = read
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            let metadata = entry.metadata().ok()?;
            (metadata.is_file() && wildcard_match(&file_pattern, &name))
                .then(|| found_file(format!("{prefix}/{name}"), entry.path(), &metadata))
        })
        .collect();
    matches.sort_by(|left, right| {
        right
            .modified
            .cmp(&left.modified)
            .then_with(|| left.archive_name.cmp(&right.archive_name))
    });
    let mut skipped = Vec::new();
    if let Some(newest) = extra.newest {
        for older in matches.split_off(newest.min(matches.len())) {
            skipped.push(skip(older.archive_name, "older than the newest"));
        }
    }
    (matches, skipped)
}

fn expand_plain_extra(path: &Path, label: &str) -> (Vec<Found>, Vec<Skipped>) {
    let Ok(metadata) = std::fs::metadata(path) else {
        return (Vec::new(), Vec::new());
    };
    if metadata.is_dir() {
        return walk_dir(path, label, false, &[]);
    }
    (
        vec![found_file(label.to_owned(), path.to_path_buf(), &metadata)],
        Vec::new(),
    )
}

pub fn wildcard_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let text: Vec<char> = text.to_lowercase().chars().collect();
    let (mut pattern_at, mut text_at) = (0, 0);
    let mut restart: Option<(usize, usize)> = None;
    while text_at < text.len() {
        if pattern.get(pattern_at) == Some(&'*') {
            restart = Some((pattern_at, text_at));
            pattern_at += 1;
        } else if pattern.get(pattern_at) == Some(&text[text_at]) {
            pattern_at += 1;
            text_at += 1;
        } else if let Some((star, matched)) = restart {
            pattern_at = star + 1;
            text_at = matched + 1;
            restart = Some((star, matched + 1));
        } else {
            return false;
        }
    }
    pattern[pattern_at..].iter().all(|letter| *letter == '*')
}

fn found_file(archive_name: String, path: PathBuf, metadata: &std::fs::Metadata) -> Found {
    Found {
        archive_name,
        path,
        len: metadata.len(),
        modified: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
    }
}

fn skip(label: String, reason: &str) -> Skipped {
    Skipped {
        label,
        reason: reason.to_owned(),
    }
}

use std::collections::HashSet;
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::log_upload::{
    DEV_LOG_CONNECT_TIMEOUT_SECONDS, DEV_LOG_HEADER_APP, DEV_LOG_HEADER_OS,
    DEV_LOG_HEADER_TIMESTAMP, DEV_LOG_HEADER_TRIGGER, DEV_LOG_MAX_BODY_BYTES, DEV_LOG_META_NAME,
    DEV_LOG_TIMEOUT_SECONDS, UPLOAD_TOKEN_HEADER,
};
use crate::logs::ROTATION_LOCK_SUFFIX;
use crate::send_logs::{ExtraPath, LOGS_ARCHIVE_PREFIX, Skipped, expand_extra, walk_dir};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevLogIncluded {
    pub name: String,
    pub size_bytes: u64,
    pub kept_bytes: u64,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevLogMeta {
    pub timestamp_utc: String,
    pub timestamp_epoch: u64,
    pub app: String,
    pub app_id: String,
    pub game: String,
    pub version: String,
    pub build_commit: String,
    pub trigger: String,
    pub install_id: String,
    pub player_name: String,
    pub launcher_started_utc: String,
    pub os: String,
    pub os_family: String,
    pub os_arch: String,
    pub os_version: Option<String>,
    pub wine_proton: Option<String>,
    pub included: Vec<DevLogIncluded>,
    pub skipped: Vec<DevLogSkipped>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DevLogSkipped {
    pub name: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevLogFile {
    pub archive_name: String,
    pub path: PathBuf,
    pub len: u64,
    pub modified_secs: u64,
}

pub fn collect_dev_log_files(
    logs_dir: Option<&Path>,
    extras: &[ExtraPath],
    exclude_names: &[&str],
) -> (Vec<DevLogFile>, Vec<Skipped>) {
    let mut files = Vec::new();
    let mut skipped = Vec::new();
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    let mut seen_names: HashSet<String> = HashSet::new();

    if let Some(dir) = logs_dir {
        let (found, dir_skipped) = walk_dir(dir, LOGS_ARCHIVE_PREFIX, true, &[]);
        skipped.extend(dir_skipped);
        for entry in found {
            let file_name = entry
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            if file_name.ends_with(ROTATION_LOCK_SUFFIX)
                || exclude_names.iter().any(|excluded| *excluded == file_name)
            {
                continue;
            }
            push_unique(
                &mut files,
                &mut seen_paths,
                &mut seen_names,
                entry.archive_name,
                entry.path,
                entry.len,
                entry.modified,
            );
        }
    }

    for extra in extras {
        let (found, extra_skipped) = expand_extra(extra, extra.folder);
        skipped.extend(extra_skipped);
        for entry in found {
            let file_name = entry
                .path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            if file_name.ends_with(ROTATION_LOCK_SUFFIX)
                || exclude_names.iter().any(|excluded| *excluded == file_name)
            {
                continue;
            }
            push_unique(
                &mut files,
                &mut seen_paths,
                &mut seen_names,
                entry.archive_name,
                entry.path,
                entry.len,
                entry.modified,
            );
        }
    }

    files.sort_by(|left, right| left.archive_name.cmp(&right.archive_name));
    (files, skipped)
}

pub fn dev_logs_signature(files: &[DevLogFile], exclude_archive_names: &[&str]) -> String {
    let mut sorted: Vec<&DevLogFile> = files
        .iter()
        .filter(|file| {
            !exclude_archive_names
                .iter()
                .any(|excluded| *excluded == file.archive_name)
        })
        .collect();
    if sorted.is_empty() {
        return String::new();
    }
    sorted.sort_by(|left, right| left.archive_name.cmp(&right.archive_name));
    let mut hasher = Sha256::new();
    for file in sorted {
        hasher.update(format!(
            "{}\n{}\n{}\n",
            file.archive_name, file.len, file.modified_secs
        ));
    }
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn pack_dev_log_bundle(
    meta: &DevLogMeta,
    files: &[DevLogFile],
    initial_skipped: &[Skipped],
    per_file_cap_bytes: u64,
    total_cap_bytes: u64,
) -> io::Result<(Vec<u8>, DevLogMeta)> {
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut final_meta = meta.clone();
    final_meta.included.clear();
    final_meta.skipped = initial_skipped
        .iter()
        .map(|skip| DevLogSkipped {
            name: skip.label.clone(),
            reason: skip.reason.clone(),
        })
        .collect();
    let mut total_bytes: u64 = 0;

    for file in files {
        let kept_estimate = file.len.min(per_file_cap_bytes);
        if total_bytes.saturating_add(kept_estimate) > total_cap_bytes {
            final_meta.skipped.push(DevLogSkipped {
                name: file.archive_name.clone(),
                reason: "over total size cap".to_owned(),
            });
            continue;
        }
        let Ok(bytes) = read_tail(&file.path, per_file_cap_bytes) else {
            final_meta.skipped.push(DevLogSkipped {
                name: file.archive_name.clone(),
                reason: "unreadable".to_owned(),
            });
            continue;
        };
        let kept_bytes = bytes.len() as u64;
        total_bytes = total_bytes.saturating_add(kept_bytes);
        writer
            .start_file(&file.archive_name, options)
            .map_err(zip_error)?;
        writer.write_all(&bytes)?;
        final_meta.included.push(DevLogIncluded {
            name: file.archive_name.clone(),
            size_bytes: file.len,
            kept_bytes,
            truncated: kept_bytes < file.len,
        });
    }

    let meta_json = serde_json::to_vec_pretty(&final_meta)
        .map_err(|error| io::Error::other(error.to_string()))?;
    writer
        .start_file(DEV_LOG_META_NAME, options)
        .map_err(zip_error)?;
    writer.write_all(&meta_json)?;
    let zip = writer.finish().map_err(zip_error)?.into_inner();
    Ok((zip, final_meta))
}

pub fn post_dev_logs(
    url: &str,
    user_agent: &str,
    token: Option<&str>,
    meta: &DevLogMeta,
    zip_bytes: &[u8],
) -> Result<String, String> {
    if zip_bytes.len() > DEV_LOG_MAX_BODY_BYTES {
        return Err("bundle too large".to_owned());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(DEV_LOG_CONNECT_TIMEOUT_SECONDS)))
        .timeout_global(Some(Duration::from_secs(DEV_LOG_TIMEOUT_SECONDS)))
        .user_agent(user_agent)
        .build()
        .into();
    let mut request = agent
        .post(url)
        .header("Content-Type", "application/zip")
        .header(DEV_LOG_HEADER_APP, sanitize_header_value(&meta.app_id))
        .header(DEV_LOG_HEADER_OS, sanitize_header_value(&meta.os_family))
        .header(
            DEV_LOG_HEADER_TIMESTAMP,
            sanitize_header_value(&meta.timestamp_utc),
        )
        .header(
            DEV_LOG_HEADER_TRIGGER,
            sanitize_header_value(&meta.trigger),
        );
    if let Some(token) = token.map(str::trim).filter(|token| !token.is_empty()) {
        request = request.header(UPLOAD_TOKEN_HEADER, token);
    }
    let response = request
        .send(zip_bytes)
        .map_err(|error| match error {
            ureq::Error::StatusCode(code) => format!("server {code}"),
            ureq::Error::Timeout(_) => "timed out".to_owned(),
            other => other.to_string(),
        })?;
    let body = response
        .into_body()
        .with_config()
        .limit(64 * 1024)
        .read_to_string()
        .unwrap_or_default();
    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&body)
        && let Some(id) = parsed.get("id").and_then(serde_json::Value::as_str)
        && !id.is_empty()
    {
        return Ok(id.to_owned());
    }
    Ok(meta.timestamp_utc.clone())
}

fn push_unique(
    files: &mut Vec<DevLogFile>,
    seen_paths: &mut HashSet<PathBuf>,
    seen_names: &mut HashSet<String>,
    archive_name: String,
    path: PathBuf,
    len: u64,
    modified: SystemTime,
) {
    let canonical = std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
    if !seen_paths.insert(canonical) {
        return;
    }
    let unique_name = unique_archive_name(&archive_name, seen_names);
    let modified_secs = modified
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    files.push(DevLogFile {
        archive_name: unique_name,
        path,
        len,
        modified_secs,
    });
}

fn unique_archive_name(desired: &str, seen: &mut HashSet<String>) -> String {
    if seen.insert(desired.to_owned()) {
        return desired.to_owned();
    }
    let mut index = 2_usize;
    loop {
        let candidate = match desired.rsplit_once('.') {
            Some((stem, ext)) => format!("{stem}-{index}.{ext}"),
            None => format!("{desired}-{index}"),
        };
        if seen.insert(candidate.clone()) {
            return candidate;
        }
        index += 1;
    }
}

fn read_tail(path: &Path, cap_bytes: u64) -> io::Result<Vec<u8>> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(cap_bytes)))?;
    let mut bytes = Vec::new();
    file.take(cap_bytes).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn sanitize_header_value(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii() && !ch.is_ascii_control())
        .collect()
}

fn zip_error(error: zip::result::ZipError) -> io::Error {
    io::Error::other(error)
}

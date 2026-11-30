use std::collections::HashSet;
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use crate::send_logs::{
    CONFIG_ARCHIVE_PREFIX, DATA_ARCHIVE_PREFIX, EXTRA_ARCHIVE_PREFIX, ExtraPath, Found,
    LOGS_ARCHIVE_PREFIX, SEND_LOGS_FILE_CAP_BYTES, SEND_LOGS_MANIFEST_NAME,
    SEND_LOGS_TOTAL_CAP_BYTES, Skipped, expand_extra, walk_dir,
};

pub struct PackInputs {
    pub logs_dir: Option<PathBuf>,
    pub config_dir: Option<PathBuf>,
    pub data_dir: Option<PathBuf>,
    pub extras: Vec<ExtraPath>,
    pub info: Vec<(String, String)>,
}

pub struct Packed {
    pub zip: Vec<u8>,
    pub manifest: String,
    pub included_names: Vec<String>,
    pub skipped: Vec<Skipped>,
}

pub fn pack_send_logs(inputs: &PackInputs) -> io::Result<Packed> {
    let (candidates, mut skipped) = gather(inputs);
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let mut total_bytes: u64 = 0;
    let mut seen_paths: HashSet<PathBuf> = HashSet::new();
    let mut included_lines = Vec::new();
    let mut included_names = Vec::new();
    for found in candidates {
        let canonical = std::fs::canonicalize(&found.path).unwrap_or_else(|_| found.path.clone());
        if !seen_paths.insert(canonical) {
            continue;
        }
        let kept_bytes = found.len.min(SEND_LOGS_FILE_CAP_BYTES);
        if total_bytes + kept_bytes > SEND_LOGS_TOTAL_CAP_BYTES {
            skipped.push(Skipped {
                label: found.archive_name,
                reason: "over the total size cap".to_owned(),
            });
            continue;
        }
        let Ok(bytes) = read_tail(&found.path, SEND_LOGS_FILE_CAP_BYTES) else {
            skipped.push(Skipped {
                label: found.archive_name,
                reason: "unreadable".to_owned(),
            });
            continue;
        };
        total_bytes += bytes.len() as u64;
        writer
            .start_file(&found.archive_name, SimpleFileOptions::default())
            .map_err(zip_error)?;
        writer.write_all(&bytes)?;
        included_lines.push(included_line(&found, bytes.len() as u64));
        included_names.push(found.archive_name);
    }
    let manifest = render_manifest(&inputs.info, &included_lines, &skipped);
    writer
        .start_file(SEND_LOGS_MANIFEST_NAME, SimpleFileOptions::default())
        .map_err(zip_error)?;
    writer.write_all(manifest.as_bytes())?;
    let zip = writer.finish().map_err(zip_error)?.into_inner();
    Ok(Packed {
        zip,
        manifest,
        included_names,
        skipped,
    })
}

fn gather(inputs: &PackInputs) -> (Vec<Found>, Vec<Skipped>) {
    let mut found = Vec::new();
    let mut skipped = Vec::new();
    let mut take = |(more_found, more_skipped): (Vec<Found>, Vec<Skipped>)| {
        found.extend(more_found);
        skipped.extend(more_skipped);
    };
    if let Some(logs) = &inputs.logs_dir {
        let (mut logs_found, logs_skipped) = walk_dir(logs, LOGS_ARCHIVE_PREFIX, true, &[]);
        logs_found.sort_by(|left, right| right.modified.cmp(&left.modified));
        take((logs_found, logs_skipped));
    }
    let exclude: Vec<PathBuf> = inputs.logs_dir.iter().cloned().collect();
    if let Some(config) = &inputs.config_dir {
        take(walk_dir(config, CONFIG_ARCHIVE_PREFIX, true, &exclude));
    }
    if let Some(data) = &inputs.data_dir {
        take(walk_dir(data, DATA_ARCHIVE_PREFIX, true, &exclude));
    }
    for (index, extra) in inputs.extras.iter().enumerate() {
        take(expand_extra(
            extra,
            &format!("{EXTRA_ARCHIVE_PREFIX}{index}"),
        ));
    }
    (found, skipped)
}

fn read_tail(path: &Path, cap_bytes: u64) -> io::Result<Vec<u8>> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    file.seek(SeekFrom::Start(len.saturating_sub(cap_bytes)))?;
    let mut bytes = Vec::new();
    file.take(cap_bytes).read_to_end(&mut bytes)?;
    Ok(bytes)
}

fn included_line(found: &Found, kept_bytes: u64) -> String {
    if kept_bytes < found.len {
        format!(
            "{}  {kept_bytes} bytes (tail of {})",
            found.archive_name, found.len
        )
    } else {
        format!("{}  {kept_bytes} bytes", found.archive_name)
    }
}

fn render_manifest(info: &[(String, String)], included: &[String], skipped: &[Skipped]) -> String {
    let mut text = String::new();
    for (label, value) in info {
        let one_line: String = value
            .chars()
            .map(|letter| if letter.is_control() { ' ' } else { letter })
            .collect();
        text.push_str(&format!("{label}: {one_line}\n"));
    }
    text.push_str("\nincluded:\n");
    for line in included {
        text.push_str(&format!("  {line}\n"));
    }
    text.push_str("\nskipped:\n");
    for skip in skipped {
        text.push_str(&format!("  {}  ({})\n", skip.label, skip.reason));
    }
    text
}

fn zip_error(error: zip::result::ZipError) -> io::Error {
    io::Error::other(error)
}

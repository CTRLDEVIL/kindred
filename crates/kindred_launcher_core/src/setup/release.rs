use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::prerequisites::{is_https_or_loopback, is_safe_relative};
use crate::setup::release_source::release_error;
use crate::setup::state::write_atomically;
use crate::setup::{
    HashCache, PART_SUFFIX, RELEASE_RECORD_FILE_NAME, ReleaseSource, ReleaseSpec, Reporter,
    SetupContext, SetupError, ZIP_SUFFIX,
};
use crate::update::{
    FileKind, ManifestFile, is_github_source, parse_manifest, verify_manifest_signature,
};

const RELEASE_STAGE_ID: &str = "release";
const FILES_UNIT: &str = "files";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PlacedFile {
    path: String,
    size: u64,
    sha256: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct RecordedFile {
    name: String,
    sha256: String,
    placed: Vec<PlacedFile>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ReleaseRecord {
    manifest_url: String,
    public_key_hex: String,
    manifest_sha256: String,
    version: Option<String>,
    files: Vec<RecordedFile>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReleaseOutcome {
    pub version: Option<String>,
    pub installed: Vec<String>,
    pub unchanged: Vec<String>,
}

impl ReleaseRecord {
    fn is_for(&self, spec: &ReleaseSpec) -> bool {
        self.manifest_url == spec.manifest_url && self.public_key_hex == spec.public_key_hex
    }

    fn intact(
        &self,
        install_dir: &Path,
        cache: &mut HashCache,
        cancel: &AtomicBool,
    ) -> Result<bool, SetupError> {
        for file in &self.files {
            if !placed_files_intact(&file.placed, install_dir, cache, cancel)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

pub fn install_release(
    spec: &ReleaseSpec,
    source: &dyn ReleaseSource,
    context: &SetupContext,
    cancel: &AtomicBool,
    reporter: &Reporter,
) -> Result<ReleaseOutcome, SetupError> {
    check_spec(spec)?;
    let manifest_bytes = source.manifest()?;
    verify_manifest_signature(&manifest_bytes, &source.signature()?, &spec.public_key_hex)
        .map_err(release_error)?;
    let manifest = parse_manifest(&manifest_bytes).map_err(release_error)?;
    let wanted: Vec<&ManifestFile> = manifest
        .files
        .iter()
        .filter(|file| match file.kind {
            FileKind::Binary => file.platform == spec.platform,
            FileKind::Source => true,
            FileKind::Launcher | FileKind::Hook => false,
        })
        .collect();
    if !wanted.iter().any(|file| file.kind == FileKind::Binary) {
        return Err(SetupError::Release(format!(
            "the release has no binary for {}",
            spec.platform
        )));
    }
    reporter.stage(RELEASE_STAGE_ID, &format!("Installing {}", spec.title));
    let install_dir = context.tools_dir.join(&spec.install_dir);
    std::fs::create_dir_all(&install_dir).map_err(|error| SetupError::io(&install_dir, &error))?;
    let mut cache = HashCache::load(&context.hash_cache_path());
    let previous = load_record(&install_dir).filter(|record| record.is_for(spec));
    let mut outcome = ReleaseOutcome {
        version: manifest.version.clone(),
        ..ReleaseOutcome::default()
    };
    let mut recorded = Vec::new();
    let total = wanted.len() as u64;
    let result = (|| {
        for (index, file) in wanted.iter().enumerate() {
            if cancel.load(Ordering::Relaxed) {
                return Err(SetupError::Cancelled);
            }
            reporter.progress(
                Some(RELEASE_STAGE_ID),
                index as u64,
                Some(total),
                FILES_UNIT,
            );
            let kept = match previous
                .as_ref()
                .and_then(|record| record.files.iter().find(|kept| kept.name == file.name))
            {
                Some(kept)
                    if kept.sha256.eq_ignore_ascii_case(&file.sha256)
                        && placed_files_intact(&kept.placed, &install_dir, &mut cache, cancel)? =>
                {
                    Some(kept.clone())
                }
                _ => None,
            };
            if let Some(kept) = kept {
                outcome.unchanged.push(file.name.clone());
                recorded.push(kept);
                continue;
            }
            let entry = fetch_and_place(spec, source, file, context, &install_dir, &mut cache)?;
            outcome.installed.push(file.name.clone());
            recorded.push(entry);
        }
        Ok(())
    })();
    let _ = cache.save(&context.hash_cache_path());
    result?;
    reporter.progress(Some(RELEASE_STAGE_ID), total, Some(total), FILES_UNIT);
    let record = ReleaseRecord {
        manifest_url: spec.manifest_url.clone(),
        public_key_hex: spec.public_key_hex.clone(),
        manifest_sha256: hex_sha256(&manifest_bytes),
        version: manifest.version,
        files: recorded,
    };
    let bytes = serde_json::to_vec_pretty(&record).map_err(release_error)?;
    write_atomically(&install_dir.join(RELEASE_RECORD_FILE_NAME), &bytes)?;
    Ok(outcome)
}

pub fn release_is_installed(
    spec: &ReleaseSpec,
    context: &SetupContext,
    cancel: &AtomicBool,
) -> bool {
    if check_spec(spec).is_err() {
        return false;
    }
    let install_dir = context.tools_dir.join(&spec.install_dir);
    let Some(record) = load_record(&install_dir).filter(|record| record.is_for(spec)) else {
        return false;
    };
    let mut cache = HashCache::load(&context.hash_cache_path());
    let intact = record
        .intact(&install_dir, &mut cache, cancel)
        .unwrap_or(false);
    let _ = cache.save(&context.hash_cache_path());
    intact
}

fn check_spec(spec: &ReleaseSpec) -> Result<(), SetupError> {
    if !is_https_or_loopback(&spec.manifest_url) && !is_github_source(&spec.manifest_url) {
        return Err(SetupError::bad_step(
            &spec.id,
            "the manifest url must be https",
        ));
    }
    if !is_safe_relative(&spec.install_dir) {
        return Err(SetupError::bad_step(
            &spec.id,
            "the install directory escapes the tools directory",
        ));
    }
    Ok(())
}

fn load_record(install_dir: &Path) -> Option<ReleaseRecord> {
    std::fs::read(install_dir.join(RELEASE_RECORD_FILE_NAME))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
}

fn placed_files_intact(
    placed: &[PlacedFile],
    install_dir: &Path,
    cache: &mut HashCache,
    cancel: &AtomicBool,
) -> Result<bool, SetupError> {
    for file in placed {
        let path = install_dir.join(&file.path);
        let size_matches =
            std::fs::metadata(&path).is_ok_and(|metadata| metadata.len() == file.size);
        if !size_matches {
            return Ok(false);
        }
        let actual = cache.sha256_of(&path, cancel, &mut |_| {})?;
        if !actual.eq_ignore_ascii_case(&file.sha256) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn fetch_and_place(
    spec: &ReleaseSpec,
    source: &dyn ReleaseSource,
    file: &ManifestFile,
    context: &SetupContext,
    install_dir: &Path,
    cache: &mut HashCache,
) -> Result<RecordedFile, SetupError> {
    let staging_dir = context.staging_dir();
    std::fs::create_dir_all(&staging_dir).map_err(|error| SetupError::io(&staging_dir, &error))?;
    let staged = staging_dir.join(&file.name);
    source.download(file, &staged)?;
    let unpack = spec.unpack_zip_binaries
        && file.kind == FileKind::Binary
        && file.name.ends_with(ZIP_SUFFIX);
    let placed_paths = if unpack {
        unpack_zip(&staged, install_dir)
    } else {
        copy_into(&staged, &file.name, install_dir).map(|()| vec![file.name.clone()])
    };
    let _ = std::fs::remove_file(&staged);
    let mut placed = Vec::new();
    for path in placed_paths? {
        let full = install_dir.join(&path);
        let size = std::fs::metadata(&full)
            .map_err(|error| SetupError::io(&full, &error))?
            .len();
        let sha256 = cache.sha256_of(&full, &AtomicBool::new(false), &mut |_| {})?;
        placed.push(PlacedFile { path, size, sha256 });
    }
    Ok(RecordedFile {
        name: file.name.clone(),
        sha256: file.sha256.clone(),
        placed,
    })
}

fn copy_into(staged: &Path, name: &str, install_dir: &Path) -> Result<(), SetupError> {
    let target = install_dir.join(name);
    let mut part_name = target.as_os_str().to_owned();
    part_name.push(PART_SUFFIX);
    let part = std::path::PathBuf::from(part_name);
    std::fs::copy(staged, &part)
        .and_then(|_| std::fs::rename(&part, &target))
        .map_err(|error| SetupError::io(&target, &error))
}

fn unpack_zip(archive_path: &Path, install_dir: &Path) -> Result<Vec<String>, SetupError> {
    let file =
        std::fs::File::open(archive_path).map_err(|error| SetupError::io(archive_path, &error))?;
    let mut archive = zip::ZipArchive::new(file).map_err(release_error)?;
    let mut placed = Vec::new();
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(release_error)?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(SetupError::Release(format!(
                "{} holds an unsafe path",
                archive_path.display()
            )));
        };
        let target = install_dir.join(&relative);
        if entry.is_dir() {
            std::fs::create_dir_all(&target).map_err(|error| SetupError::io(&target, &error))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).map_err(|error| SetupError::io(parent, &error))?;
        }
        let mut part_name = target.as_os_str().to_owned();
        part_name.push(PART_SUFFIX);
        let part = std::path::PathBuf::from(part_name);
        std::fs::File::create(&part)
            .and_then(|mut out| std::io::copy(&mut entry, &mut out))
            .and_then(|_| std::fs::rename(&part, &target))
            .map_err(|error| SetupError::io(&target, &error))?;
        placed.push(relative.to_string_lossy().replace('\\', "/"));
    }
    Ok(placed)
}

fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

use std::fs;
use std::path::{Path, PathBuf};

use kindred_launcher_core::update::CHANGES_SCHEMA_VERSION;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::error::ReleaseError;
use crate::key::encode_hex;
use crate::manifest::{FileSpec, ManifestRequest, read_changes_file};

pub fn write_manifest(request: &ManifestRequest) -> Result<PathBuf, ReleaseError> {
    let manifest = build_manifest_json(request)?;
    let mut text = serde_json::to_string_pretty(&manifest)
        .map_err(|error| ReleaseError::BadManifest(error.to_string()))?;
    text.push('\n');
    fs::write(&request.out, text).map_err(|source| ReleaseError::Io {
        path: request.out.clone(),
        source,
    })?;
    Ok(request.out.clone())
}

pub fn build_manifest_json(request: &ManifestRequest) -> Result<Value, ReleaseError> {
    let changes = match &request.changes {
        Some(path) => read_changes_file(path)?,
        None => Vec::new(),
    };
    let files = request
        .files
        .iter()
        .map(|spec| file_json(spec, request.launcher_folder.as_deref()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(json!({
        "channel": request.channel,
        "version": request.version,
        "commit": request.commit,
        "commit_time": request.commit_time,
        "changes_schema": CHANGES_SCHEMA_VERSION,
        "changes": changes,
        "files": files,
    }))
}

fn file_json(spec: &FileSpec, launcher_folder: Option<&str>) -> Result<Value, ReleaseError> {
    let bytes = fs::read(&spec.path).map_err(|source| ReleaseError::Io {
        path: spec.path.clone(),
        source,
    })?;
    let plain_name = file_name(&spec.path)?;
    let name = match launcher_folder {
        Some(folder) if spec.kind == "launcher" => format!("{folder}/{plain_name}"),
        _ => plain_name,
    };
    let mut file = json!({
        "name": name,
        "kind": spec.kind,
        "platform": spec.platform,
        "size": bytes.len(),
        "sha256": encode_hex(&Sha256::digest(&bytes)),
    });
    if let Some(game) = &spec.game {
        file["game"] = json!(game);
    }
    Ok(file)
}

fn file_name(path: &Path) -> Result<String, ReleaseError> {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .ok_or_else(|| ReleaseError::Usage(format!("{} has no file name", path.display())))
}

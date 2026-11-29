use std::path::PathBuf;

use crate::error::ReleaseError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileSpec {
    pub kind: String,
    pub platform: String,
    pub game: Option<String>,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct ManifestRequest {
    pub out: PathBuf,
    pub channel: String,
    pub version: String,
    pub commit: String,
    pub commit_time: u64,
    pub changes: Option<PathBuf>,
    pub launcher_folder: Option<String>,
    pub files: Vec<FileSpec>,
}

pub fn parse_manifest_request(
    named: &[(String, String)],
    positional: &[String],
) -> Result<ManifestRequest, ReleaseError> {
    if !positional.is_empty() {
        return Err(ReleaseError::Usage(
            "manifest takes only --flags, see manifest --help".to_owned(),
        ));
    }
    let commit_time_text = one(named, "--commit-time")?;
    let commit_time = commit_time_text.parse().map_err(|_| {
        ReleaseError::Usage(format!(
            "--commit-time must be unix seconds, got {commit_time_text}"
        ))
    })?;
    let files = named
        .iter()
        .filter(|(name, _)| name == "--file")
        .map(|(_, value)| parse_file_spec(value))
        .collect::<Result<Vec<_>, _>>()?;
    if files.is_empty() {
        return Err(ReleaseError::Usage("manifest needs a --file".to_owned()));
    }
    Ok(ManifestRequest {
        out: one(named, "--out")?.into(),
        channel: one(named, "--channel")?,
        version: one(named, "--version")?,
        commit: one(named, "--commit")?,
        commit_time,
        changes: optional(named, "--changes").map(PathBuf::from),
        launcher_folder: launcher_folder(named)?,
        files,
    })
}

fn optional(named: &[(String, String)], flag: &str) -> Option<String> {
    named
        .iter()
        .find(|(name, _)| name == flag)
        .map(|(_, value)| value.clone())
}

fn launcher_folder(named: &[(String, String)]) -> Result<Option<String>, ReleaseError> {
    let Some(folder) = optional(named, "--launcher-folder") else {
        return Ok(None);
    };
    let plain = !folder.is_empty()
        && folder != "."
        && folder != ".."
        && !folder.contains(['/', '\\', ':', '\0']);
    if plain {
        Ok(Some(folder))
    } else {
        Err(ReleaseError::Usage(format!(
            "--launcher-folder {folder}: expected one plain folder name"
        )))
    }
}

fn one(named: &[(String, String)], flag: &str) -> Result<String, ReleaseError> {
    optional(named, flag).ok_or_else(|| ReleaseError::Usage(format!("missing {flag}")))
}

fn parse_file_spec(text: &str) -> Result<FileSpec, ReleaseError> {
    let bad = || {
        ReleaseError::Usage(format!(
            "--file {text}: expected <kind>:<platform>[:<game>]=<path>"
        ))
    };
    let (head, path) = text.split_once('=').ok_or_else(bad)?;
    let parts: Vec<&str> = head.split(':').collect();
    let (kind, platform, game) = match parts.as_slice() {
        [kind, platform] => (*kind, *platform, None),
        [kind, platform, game] => (*kind, *platform, Some((*game).to_owned())),
        _ => return Err(bad()),
    };
    if !matches!(kind, "launcher" | "hook" | "binary") {
        return Err(ReleaseError::Usage(format!(
            "--file {text}: kind must be launcher, hook or binary"
        )));
    }
    if platform.is_empty() || path.is_empty() || game.as_deref() == Some("") {
        return Err(bad());
    }
    Ok(FileSpec {
        kind: kind.to_owned(),
        platform: platform.to_owned(),
        game,
        path: path.into(),
    })
}

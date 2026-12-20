use serde::Deserialize;

use crate::update::{ChangeEntry, UpdateError, lenient_changelog, lenient_changes, short_commit};

const HOOK_PLATFORM: &str = "windows";
const PATH_SEPARATOR: char = '/';

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Manifest {
    pub channel: String,
    pub commit: String,
    #[serde(default)]
    pub commit_time: u64,
    #[serde(default)]
    pub built_at: u64,
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub changes_schema: u32,
    #[serde(default, deserialize_with = "lenient_changes")]
    pub changes: Vec<ChangeEntry>,
    #[serde(default, deserialize_with = "lenient_changelog")]
    pub changelog: Option<String>,
    pub files: Vec<ManifestFile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ManifestFile {
    pub name: String,
    pub kind: FileKind,
    #[serde(default)]
    pub game: Option<String>,
    pub platform: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    Launcher,
    Hook,
    Binary,
    Source,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameHook {
    pub game_id: String,
    pub file: ManifestFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameFile {
    pub game_id: String,
    pub file: ManifestFile,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatePlan {
    pub launcher: ManifestFile,
    pub hooks: Vec<GameHook>,
    pub game_files: Vec<GameFile>,
}

impl UpdatePlan {
    pub fn hook_for(&self, game_id: &str) -> Option<&ManifestFile> {
        self.hooks
            .iter()
            .find(|hook| hook.game_id == game_id)
            .map(|hook| &hook.file)
    }

    pub fn game_file(&self, game_id: &str, name: &str) -> Option<&ManifestFile> {
        let exact = self
            .game_files
            .iter()
            .find(|game_file| game_file.game_id == game_id && game_file.file.name == name)
            .map(|game_file| &game_file.file);
        if exact.is_some() || name.contains(PATH_SEPARATOR) {
            return exact;
        }
        self.game_files
            .iter()
            .find(|game_file| game_file.game_id == game_id && game_file.file.local_name() == name)
            .map(|game_file| &game_file.file)
    }

    pub fn game_files_for(&self, game_id: &str) -> Vec<&ManifestFile> {
        self.game_files
            .iter()
            .filter(|game_file| game_file.game_id == game_id)
            .map(|game_file| &game_file.file)
            .collect()
    }

    pub fn has_game_files_for(&self, game_id: &str) -> bool {
        self.game_files
            .iter()
            .any(|game_file| game_file.game_id == game_id)
    }
}

impl Manifest {
    pub fn build_name(&self) -> String {
        match self.version.as_deref().map(str::trim) {
            Some(version) if !version.is_empty() => version.to_owned(),
            _ => short_commit(&self.commit).to_owned(),
        }
    }
}

impl ManifestFile {
    pub fn local_name(&self) -> &str {
        self.name
            .rsplit(PATH_SEPARATOR)
            .next()
            .unwrap_or(&self.name)
    }

    pub fn game_id<'a>(&'a self, default_game_id: &'a str) -> &'a str {
        self.game.as_deref().unwrap_or(default_game_id)
    }
}

pub fn parse_manifest(bytes: &[u8]) -> Result<Manifest, UpdateError> {
    let manifest: Manifest = serde_json::from_slice(bytes)
        .map_err(|error| UpdateError::BadManifest(error.to_string()))?;
    if manifest.commit.is_empty() {
        return Err(UpdateError::BadManifest("no commit".to_owned()));
    }
    if let Some(file) = manifest
        .files
        .iter()
        .find(|file| !is_safe_file_path(&file.name))
    {
        return Err(UpdateError::BadManifest(format!(
            "unsafe file name {:?}",
            file.name
        )));
    }
    Ok(manifest)
}

pub fn pick_files(
    manifest: &Manifest,
    platform: &str,
    default_game_id: &str,
) -> Result<UpdatePlan, UpdateError> {
    let launcher = manifest
        .files
        .iter()
        .find(|file| file.kind == FileKind::Launcher && file.platform == platform)
        .cloned()
        .ok_or_else(|| UpdateError::MissingFile(format!("launcher for {platform}")))?;
    let mut hooks: Vec<GameHook> = Vec::new();
    for file in manifest
        .files
        .iter()
        .filter(|file| file.kind == FileKind::Hook && file.platform == HOOK_PLATFORM)
    {
        let game_id = file.game_id(default_game_id);
        if !hooks.iter().any(|hook| hook.game_id == game_id) {
            hooks.push(GameHook {
                game_id: game_id.to_owned(),
                file: file.clone(),
            });
        }
    }
    let game_files: Vec<GameFile> = manifest
        .files
        .iter()
        .filter(|file| file.kind == FileKind::Binary)
        .map(|file| GameFile {
            game_id: file.game_id(default_game_id).to_owned(),
            file: file.clone(),
        })
        .collect();
    if hooks.is_empty() && game_files.is_empty() {
        return Err(UpdateError::MissingFile(
            "hook dll or game files".to_owned(),
        ));
    }
    Ok(UpdatePlan {
        launcher,
        hooks,
        game_files,
    })
}

fn is_safe_file_path(path: &str) -> bool {
    path.split(PATH_SEPARATOR).all(is_plain_file_name)
}

fn is_plain_file_name(name: &str) -> bool {
    !name.is_empty() && name != ".." && name != "." && !name.contains(['/', '\\', ':', '\0'])
}

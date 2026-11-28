use std::path::Path;

use kindred_launcher_core::update::ChangeEntry;
use serde::Deserialize;

use crate::error::ReleaseError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChangesFile {
    #[serde(default)]
    change: Vec<ChangeEntry>,
}

pub fn read_changes_file(path: &Path) -> Result<Vec<ChangeEntry>, ReleaseError> {
    let text = std::fs::read_to_string(path).map_err(|source| ReleaseError::Io {
        path: path.to_owned(),
        source,
    })?;
    let file: ChangesFile = toml::from_str(&text)
        .map_err(|error| ReleaseError::BadChanges(format!("{}: {error}", path.display())))?;
    if let Some(entry) = file
        .change
        .iter()
        .find(|entry| entry.text.trim().is_empty())
    {
        return Err(ReleaseError::BadChanges(format!(
            "{}: a {:?} change has no text",
            path.display(),
            entry.kind
        )));
    }
    Ok(file.change)
}

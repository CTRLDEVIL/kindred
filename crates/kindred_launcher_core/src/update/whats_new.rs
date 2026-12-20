use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::update::{
    AvailableUpdate, ChangeEntry, ChangelogSection, WHATS_NEW_FILE_NAME, changelog_sections,
    lenient_changelog, short_commit,
};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WhatsNew {
    #[serde(default)]
    pub version: Option<String>,
    pub commit: String,
    #[serde(default)]
    pub changes: Vec<ChangeEntry>,
    #[serde(
        default,
        deserialize_with = "lenient_changelog",
        skip_serializing_if = "Option::is_none"
    )]
    pub changelog: Option<String>,
}

impl WhatsNew {
    pub fn of_update(update: &AvailableUpdate) -> Self {
        Self {
            version: update.manifest.version.clone(),
            commit: update.manifest.commit.clone(),
            changes: update.manifest.whats_new().to_vec(),
            changelog: update.manifest.changelog.clone(),
        }
    }

    pub fn save_in(&self, dir: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(dir)?;
        let bytes = serde_json::to_vec_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(dir.join(WHATS_NEW_FILE_NAME), bytes)
    }

    pub fn load_from(dir: &Path) -> Option<Self> {
        let bytes = std::fs::read(dir.join(WHATS_NEW_FILE_NAME)).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn sections(&self) -> Vec<ChangelogSection> {
        changelog_sections(&self.changes, self.changelog.as_deref())
    }

    pub fn is_empty(&self) -> bool {
        self.sections().is_empty()
    }

    pub fn build_name(&self) -> String {
        match self.version.as_deref().map(str::trim) {
            Some(version) if !version.is_empty() => version.to_owned(),
            _ => short_commit(&self.commit).to_owned(),
        }
    }

    pub fn title(&self) -> String {
        match self.version.as_deref().map(str::trim) {
            Some(version) if !version.is_empty() => format!("What's new in {version}"),
            _ => "What's new".to_owned(),
        }
    }
}

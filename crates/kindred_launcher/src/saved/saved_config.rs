use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use kindred_launcher_core::{GameProfile, LauncherScale};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedConfig<G> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_dir: Option<PathBuf>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub check_for_updates: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub send_logs: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_id: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub game_dirs: BTreeMap<String, PathBuf>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub motion: bool,
    #[serde(default, skip_serializing_if = "is_default_scale")]
    pub scale: LauncherScale,
    #[serde(flatten)]
    pub game: G,
}

pub trait GameSettings: Default + Serialize + serde::de::DeserializeOwned {}

impl<G: Default + Serialize + serde::de::DeserializeOwned> GameSettings for G {}

impl<G: Default> Default for SavedConfig<G> {
    fn default() -> Self {
        Self {
            game_dir: None,
            check_for_updates: true,
            update_url: None,
            send_logs: true,
            install_id: None,
            game_dirs: BTreeMap::new(),
            motion: true,
            scale: LauncherScale::default(),
            game: G::default(),
        }
    }
}

impl<G> SavedConfig<G> {
    pub fn game_dir_for<P: GameProfile + ?Sized>(&self, profile: &P) -> Option<&PathBuf> {
        if profile.game_dir_in_legacy_config_field() {
            self.game_dir.as_ref()
        } else {
            self.game_dirs.get(profile.game_id())
        }
    }

    pub fn set_game_dir_for<P: GameProfile + ?Sized>(&mut self, profile: &P, dir: Option<PathBuf>) {
        if profile.game_dir_in_legacy_config_field() {
            self.game_dir = dir;
        } else if let Some(dir) = dir {
            self.game_dirs.insert(profile.game_id().to_owned(), dir);
        } else {
            self.game_dirs.remove(profile.game_id());
        }
    }
}

impl<G: GameSettings> SavedConfig<G> {
    pub fn parse(text: &str) -> Self {
        toml::from_str(text).unwrap_or_default()
    }

    pub fn render(&self) -> String {
        toml::to_string(self).unwrap_or_default()
    }

    pub fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.render())
    }
}

fn enabled() -> bool {
    true
}

fn is_enabled(value: &bool) -> bool {
    *value
}

fn is_default_scale(value: &LauncherScale) -> bool {
    *value == LauncherScale::default()
}

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use kindred_launcher_core::download::{DEFAULT_FILES_AT_ONCE, MAX_FILES_AT_ONCE};
use kindred_launcher_core::settings::{GAME_DIR_SETTING_ID, SettingField, SettingValue, Settings};
use kindred_launcher_core::wine_path::home_text;
use kindred_launcher_core::{GameProfile, LauncherScale};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SavedConfig<G> {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_dir: Option<PathBuf>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub check_for_updates: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub update_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skipped_update_commit: Option<String>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub send_logs: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_id: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub game_dirs: BTreeMap<String, PathBuf>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub game_settings: BTreeMap<String, BTreeMap<String, SettingValue>>,
    #[serde(default = "enabled", skip_serializing_if = "is_enabled")]
    pub motion: bool,
    #[serde(default, skip_serializing_if = "is_default_scale")]
    pub scale: LauncherScale,
    #[serde(
        default = "default_files_at_once",
        skip_serializing_if = "is_default_files_at_once"
    )]
    pub files_at_once: usize,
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
            skipped_update_commit: None,
            send_logs: true,
            install_id: None,
            game_dirs: BTreeMap::new(),
            game_settings: BTreeMap::new(),
            motion: true,
            scale: LauncherScale::default(),
            files_at_once: DEFAULT_FILES_AT_ONCE,
            game: G::default(),
        }
    }
}

impl<G> SavedConfig<G> {
    pub fn files_at_once(&self) -> usize {
        self.files_at_once.clamp(1, MAX_FILES_AT_ONCE)
    }

    pub fn set_files_at_once(&mut self, files: usize) {
        self.files_at_once = files.clamp(1, MAX_FILES_AT_ONCE);
    }

    pub fn game_dir_for<P: GameProfile + ?Sized>(&self, profile: &P) -> Option<PathBuf> {
        if declares_game_dir(&profile.settings()) {
            return self.settings_for(profile, None).path(GAME_DIR_SETTING_ID);
        }
        if profile.game_dir_in_legacy_config_field() {
            self.game_dir.clone()
        } else {
            self.game_dirs.get(profile.game_id()).cloned()
        }
    }

    pub fn set_game_dir_for<P: GameProfile + ?Sized>(&mut self, profile: &P, dir: Option<PathBuf>) {
        if declares_game_dir(&profile.settings()) {
            let text = dir.map(|dir| dir.display().to_string()).unwrap_or_default();
            self.set_setting_for(profile, GAME_DIR_SETTING_ID, SettingValue::Text(text));
        } else if profile.game_dir_in_legacy_config_field() {
            self.game_dir = dir;
        } else if let Some(dir) = dir {
            self.game_dirs.insert(profile.game_id().to_owned(), dir);
        } else {
            self.game_dirs.remove(profile.game_id());
        }
    }

    pub fn settings_for<P: GameProfile + ?Sized>(
        &self,
        profile: &P,
        game_dir: Option<&Path>,
    ) -> Settings {
        let home = home_text();
        Settings::resolve(
            &profile.settings(),
            &self.stored_settings(profile),
            &home,
            game_dir,
        )
    }

    pub fn setting_value_for<P: GameProfile + ?Sized>(
        &self,
        profile: &P,
        field: &SettingField,
    ) -> SettingValue {
        field.value_or_default(self.stored_settings(profile).get(field.id))
    }

    pub fn set_setting_for<P: GameProfile + ?Sized>(
        &mut self,
        profile: &P,
        id: &str,
        value: SettingValue,
    ) {
        self.game_settings
            .entry(profile.game_id().to_owned())
            .or_default()
            .insert(id.to_owned(), value);
    }

    pub fn clear_setting_for<P: GameProfile + ?Sized>(&mut self, profile: &P, id: &str) {
        let game_id = profile.game_id();
        if let Some(map) = self.game_settings.get_mut(game_id) {
            map.remove(id);
            if map.is_empty() {
                self.game_settings.remove(game_id);
            }
        }
    }

    fn stored_settings<P: GameProfile + ?Sized>(
        &self,
        profile: &P,
    ) -> BTreeMap<String, SettingValue> {
        self.game_settings
            .get(profile.game_id())
            .cloned()
            .unwrap_or_default()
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

fn default_files_at_once() -> usize {
    DEFAULT_FILES_AT_ONCE
}

fn is_default_files_at_once(value: &usize) -> bool {
    *value == DEFAULT_FILES_AT_ONCE
}

fn is_default_scale(value: &LauncherScale) -> bool {
    *value == LauncherScale::default()
}

fn declares_game_dir(fields: &[SettingField]) -> bool {
    fields.iter().any(|field| field.id == GAME_DIR_SETTING_ID)
}

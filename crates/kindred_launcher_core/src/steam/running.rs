use std::path::Path;

use crate::settings::{REFUSE_WITH_STEAM_SETTING_ID, SettingField, Settings};

pub const STEAM_CLIENT_PROCESS_NAMES: [&str; 2] = ["steam", "steamwebhelper"];
const PROC_ROOT: &str = "/proc";

pub fn refuse_with_steam_field() -> SettingField {
    SettingField::bool(
        REFUSE_WITH_STEAM_SETTING_ID,
        "Refuse to start the game while Steam is running",
        false,
    )
}

/// The refusal text when the profile opted in and a Steam client process is running, else `None`.
pub fn steam_running_refusal(settings: &Settings) -> Option<String> {
    if !settings.bool(REFUSE_WITH_STEAM_SETTING_ID) {
        return None;
    }
    running_steam_process().map(|name| {
        format!(
            "Steam is running (process {name}). Close Steam completely, then start the game again."
        )
    })
}

pub fn running_steam_process() -> Option<String> {
    steam_process_in(Path::new(PROC_ROOT))
}

pub fn steam_process_in(proc_root: &Path) -> Option<String> {
    std::fs::read_dir(proc_root)
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
        })
        .find_map(|entry| {
            // Proton's own `steam.exe` stub has the extension in its name, so it never matches.
            let name = std::fs::read_to_string(entry.path().join("comm")).ok()?;
            let name = name.trim();
            STEAM_CLIENT_PROCESS_NAMES
                .contains(&name)
                .then(|| name.to_owned())
        })
}

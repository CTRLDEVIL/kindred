use std::path::{Path, PathBuf};

use kindred_launcher::saved::SavedConfig;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::settings::{SettingValue, Settings, expand_path};

use crate::one_game::{FIELDED_SOLO_GAME, SOLO_GAME, SoloSettings, solo_launcher};

const HOME_FOR_TESTS: &str = "/home/tester";
const OLD_CONFIG_WITHOUT_SETTINGS: &str =
    "motion = false\nnickname = \"Jay\"\n[game_dirs]\nsolo = \"/games/solo\"\n";

fn stored(pairs: &[(&str, SettingValue)]) -> std::collections::BTreeMap<String, SettingValue> {
    pairs
        .iter()
        .map(|(id, value)| ((*id).to_owned(), value.clone()))
        .collect()
}

fn resolved(pairs: &[(&str, SettingValue)], game_dir: Option<&Path>) -> Settings {
    Settings::resolve(
        &FIELDED_SOLO_GAME.settings(),
        &stored(pairs),
        HOME_FOR_TESTS,
        game_dir,
    )
}

#[test]
fn a_game_that_declares_nothing_has_no_fields() {
    assert!(SOLO_GAME.settings().is_empty());
    assert_eq!(resolved(&[], None).path("anything"), None);
}

#[test]
fn defaults_fill_every_missing_field() {
    let settings = resolved(&[], None);
    assert!(settings.bool("windowed"));
    assert_eq!(settings.choice("renderer"), Some("dx12"));
    assert_eq!(settings.text("nickname"), Some(""));
    assert_eq!(
        settings.path("game_dir"),
        Some(PathBuf::from("/home/tester/Games/solo"))
    );
}

#[test]
fn paths_expand_home_and_the_game_folder() {
    assert_eq!(expand_path("~/x", "/h", ""), "/h/x");
    assert_eq!(expand_path("~", "/h", ""), "/h");
    assert_eq!(expand_path("~other/x", "/h", ""), "~other/x");
    assert_eq!(expand_path("{home}/a/{game_dir}", "/h", "/g"), "/h/a//g");
    let settings = resolved(&[], None);
    assert_eq!(
        settings.path("config"),
        Some(PathBuf::from("/home/tester/Games/solo/solo.ini"))
    );
    let detected = resolved(&[], Some(Path::new("/found/solo")));
    assert_eq!(
        detected.path("config"),
        Some(PathBuf::from("/found/solo/solo.ini"))
    );
}

#[test]
fn stored_values_win_and_bad_ones_fall_back_to_the_default() {
    let settings = resolved(
        &[
            ("windowed", SettingValue::Bool(false)),
            ("renderer", SettingValue::Text("vulkan".to_owned())),
            ("nickname", SettingValue::Text("Mira".to_owned())),
        ],
        None,
    );
    assert!(!settings.bool("windowed"));
    assert_eq!(settings.choice("renderer"), Some("vulkan"));
    assert_eq!(settings.text("nickname"), Some("Mira"));
    let bad = resolved(
        &[
            ("windowed", SettingValue::Text("yes".to_owned())),
            ("renderer", SettingValue::Text("opengl".to_owned())),
        ],
        None,
    );
    assert!(bad.bool("windowed"));
    assert_eq!(bad.choice("renderer"), Some("dx12"));
}

#[test]
fn getters_do_not_cross_kinds() {
    let settings = resolved(&[], None);
    assert_eq!(settings.text("renderer"), None);
    assert_eq!(settings.choice("nickname"), None);
    assert_eq!(settings.path("nickname"), None);
    assert!(!settings.bool("renderer"));
}

#[test]
fn values_round_trip_through_the_saved_file() {
    let mut config = SavedConfig::<SoloSettings>::default();
    config.set_setting_for(&FIELDED_SOLO_GAME, "windowed", SettingValue::Bool(false));
    config.set_setting_for(
        &FIELDED_SOLO_GAME,
        "nickname",
        SettingValue::Text("Mira".to_owned()),
    );
    let again = SavedConfig::<SoloSettings>::parse(&config.render());
    assert_eq!(again, config);
    let settings = again.settings_for(&FIELDED_SOLO_GAME, None);
    assert!(!settings.bool("windowed"));
    assert_eq!(settings.text("nickname"), Some("Mira"));
}

#[test]
fn an_old_file_without_the_section_still_loads_with_defaults() {
    let config = SavedConfig::<SoloSettings>::parse(OLD_CONFIG_WITHOUT_SETTINGS);
    assert!(!config.motion);
    assert!(config.game_settings.is_empty());
    assert_eq!(
        config.game_dir_for(&SOLO_GAME),
        Some(PathBuf::from("/games/solo"))
    );
    assert!(
        config
            .settings_for(&FIELDED_SOLO_GAME, None)
            .bool("windowed")
    );
}

#[test]
fn a_declared_game_dir_field_is_the_game_folder() {
    let mut config = SavedConfig::<SoloSettings>::default();
    let home = dirs::home_dir().expect("a home folder");
    assert_eq!(
        config.game_dir_for(&FIELDED_SOLO_GAME),
        Some(home.join("Games/solo"))
    );
    config.set_game_dir_for(&FIELDED_SOLO_GAME, Some("/games/other".into()));
    assert_eq!(
        config.game_dir_for(&FIELDED_SOLO_GAME),
        Some(PathBuf::from("/games/other"))
    );
    assert!(config.game_dirs.is_empty());
    config.set_game_dir_for(&FIELDED_SOLO_GAME, None);
    assert_eq!(config.game_dir_for(&FIELDED_SOLO_GAME), None);
}

#[test]
fn the_launcher_carries_the_settings_and_follows_a_change() {
    let mut launcher = solo_launcher();
    assert!(!launcher.settings.bool("windowed"));
    launcher.profile = &FIELDED_SOLO_GAME;
    launcher.refresh_settings();
    assert!(launcher.settings.bool("windowed"));
    launcher
        .config
        .set_setting_for(&FIELDED_SOLO_GAME, "windowed", SettingValue::Bool(false));
    launcher.refresh_settings();
    assert!(!launcher.settings.bool("windowed"));
}

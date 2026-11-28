use kindred_launcher::saved::SavedConfig;

use crate::one_game::{SOLO_GAME, SoloSettings};

const WRITTEN_BY_AN_EARLIER_BUILD: &str = "motion = false\nnickname = \"Jay\"\n";

#[test]
fn a_file_written_before_the_split_still_loads_its_game_settings() {
    let config = SavedConfig::<SoloSettings>::parse(WRITTEN_BY_AN_EARLIER_BUILD);
    assert!(!config.motion);
    assert_eq!(config.game.nickname.as_deref(), Some("Jay"));
}

#[test]
fn settings_round_trip_with_the_game_part_beside_the_launcher_part() {
    let mut config = SavedConfig::<SoloSettings>::default();
    config.game.nickname = Some("Mira".to_owned());
    config.send_logs = false;
    let again = SavedConfig::<SoloSettings>::parse(&config.render());
    assert_eq!(again, config);
}

#[test]
fn a_game_dir_is_kept_per_game_unless_the_game_owns_the_legacy_field() {
    let mut config = SavedConfig::<SoloSettings>::default();
    config.set_game_dir_for(&SOLO_GAME, Some("/games/solo".into()));
    assert_eq!(
        config
            .game_dir_for(&SOLO_GAME)
            .map(|dir| dir.display().to_string()),
        Some("/games/solo".to_owned())
    );
    assert!(config.game_dir.is_none());
}

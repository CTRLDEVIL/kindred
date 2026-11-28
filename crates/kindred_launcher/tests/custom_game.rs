use std::ffi::OsString;
use std::path::PathBuf;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::second_copy::build_command;
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;

use crate::one_game::{CUSTOM_SOLO_GAME, SOLO_GAME, SoloGame};

const SCRATCH_DIR: &str = "../../target/test-scratch/kindred_launcher/custom_game";
const LINK_PORT: u16 = 7000;

fn custom_install() -> GameInstall<SoloGame> {
    let game_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SCRATCH_DIR);
    std::fs::create_dir_all(&game_dir).expect("scratch dir is creatable");
    std::fs::write(game_dir.join("SoloGame.exe"), b"MZ").expect("exe is writable");
    GameInstall {
        profile: &CUSTOM_SOLO_GAME,
        steamapps_dir: game_dir.clone(),
        game_dir,
        proton_prefix: None,
    }
}

#[test]
fn the_custom_game_uses_neither_steam_nor_a_steam_prefix() {
    assert!(!CUSTOM_SOLO_GAME.uses_steam());
    assert!(SOLO_GAME.uses_steam());
    let game = custom_install();
    assert_eq!(game.proton_compat_dir(&Settings::default()), None);
    assert_eq!(
        game.prefix_dir(&Settings::default()),
        Some(game.game_dir.join("prefix"))
    );
}

#[test]
fn the_custom_game_builds_its_own_command_with_its_env() {
    let game = custom_install();
    let command = build_command(
        &game,
        &Settings::default(),
        LINK_PORT,
        "host",
        None,
        None,
        None,
    )
    .unwrap();
    let dir = game.game_dir.to_string_lossy().into_owned();
    assert_eq!(command.program, PathBuf::from("umu-run"));
    assert_eq!(
        command.args,
        vec![
            OsString::from(format!("{dir}/SoloGame.exe")),
            OsString::from("--solo"),
        ]
    );
    assert_eq!(command.current_dir, game.game_dir);
    for pair in [
        ("WINEPREFIX".to_owned(), format!("{dir}/prefix")),
        ("PROTONPATH".to_owned(), "GE-Proton".to_owned()),
        ("SOLO_FLAG".to_owned(), "1".to_owned()),
    ] {
        assert!(command.envs.contains(&pair), "missing env {}", pair.0);
    }
    assert!(
        command
            .envs
            .iter()
            .all(|(name, _)| !name.starts_with("STEAM"))
    );
}

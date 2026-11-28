use std::path::PathBuf;

use kindred_launcher::launcher::Launcher;
use kindred_launcher_core::steam::GameInstall;

use crate::one_game::{CUSTOM_SOLO_GAME, SoloSession, solo_launcher};

const SCRATCH_DIR: &str = "../../target/test-scratch/kindred_launcher/self_check";

fn custom_launcher(name: &str, with_exe: bool) -> (Launcher<SoloSession>, PathBuf) {
    let game_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(SCRATCH_DIR)
        .join(name);
    let _ = std::fs::remove_dir_all(&game_dir);
    std::fs::create_dir_all(&game_dir).expect("scratch dir is creatable");
    if with_exe {
        std::fs::write(game_dir.join("SoloGame.exe"), b"MZ").expect("exe is writable");
    }
    let mut launcher = solo_launcher();
    launcher.profile = &CUSTOM_SOLO_GAME;
    launcher.game = Some(GameInstall {
        profile: &CUSTOM_SOLO_GAME,
        steamapps_dir: game_dir.clone(),
        game_dir: game_dir.clone(),
        proton_prefix: None,
    });
    launcher.dll_source = Some(game_dir.join("solo_hook.dll"));
    (launcher, game_dir)
}

#[test]
fn the_reference_custom_profile_reports_its_resolved_launch_and_is_ready() {
    let (launcher, game_dir) = custom_launcher("ready", true);
    let report = launcher.self_check();
    let text = report.render();
    let dir = game_dir.display();
    assert!(report.ready(), "{text}");
    assert_eq!(report.exit_code(), 0);
    for expected in [
        "method: custom, native",
        "program: umu-run",
        &format!("args: {dir}/SoloGame.exe --solo"),
        &format!("working dir: {dir}"),
        &format!("prefix: {dir}/prefix"),
        &format!("WINEPREFIX={dir}/prefix"),
        "PROTONPATH=GE-Proton",
        "game exe",
    ] {
        assert!(text.contains(expected), "missing {expected:?} in\n{text}");
    }
}

#[test]
fn env_values_are_hidden_except_for_the_kindred_built_keys() {
    let (launcher, _) = custom_launcher("env", true);
    let text = launcher.self_check().render();
    assert!(text.contains("SOLO_FLAG"), "{text}");
    assert!(!text.contains("SOLO_FLAG=1"), "{text}");
    assert!(text.contains("SOLOTOGETHER_"), "{text}");
}

#[test]
fn a_missing_game_exe_makes_the_check_fail() {
    let (launcher, _) = custom_launcher("missing", false);
    let report = launcher.self_check();
    assert!(!report.ready());
    assert_eq!(report.exit_code(), 1);
    assert!(
        report.render().contains("MISS game exe"),
        "{}",
        report.render()
    );
}

#[test]
fn no_game_folder_and_no_mod_dll_are_both_missing() {
    let mut launcher = solo_launcher();
    launcher.game = None;
    let report = launcher.self_check();
    assert!(!report.ready());
    assert!(report.render().contains("MISS game folder: not found"));
    let (mut launcher, _) = custom_launcher("no-dll", true);
    launcher.dll_source = None;
    assert!(launcher.self_check().render().contains("MISS mod dll"));
}

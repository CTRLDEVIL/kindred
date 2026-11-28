use std::path::PathBuf;

use kindred_launcher::game_setup::{SetupPhase, StepState};
use kindred_launcher::launcher::Launcher;
use kindred_launcher_core::setup::{SETUP_STATE_FILE_NAME, SetupState};
use kindred_launcher_core::steam::GameInstall;

use crate::one_game::{SKIPPABLE_SOLO_GAME, STEPS_SOLO_GAME, SoloGame, SoloSession, solo_launcher};

const SCRATCH_DIR: &str = "../../target/test-scratch/kindred_launcher/setup_skip";

fn scratch(name: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(SCRATCH_DIR)
        .join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("game")).expect("scratch dir is creatable");
    dir
}

fn launcher_for(profile: &'static SoloGame, dir: &std::path::Path) -> Launcher<SoloSession> {
    let mut launcher = solo_launcher();
    launcher.profile = profile;
    launcher.game = Some(GameInstall {
        profile,
        steamapps_dir: dir.join("game"),
        game_dir: dir.join("game"),
        proton_prefix: None,
    });
    launcher.refresh_setup_in(Some(&dir.join("work")));
    launcher
}

fn saved_in(dir: &std::path::Path) -> SetupState {
    SetupState::load(
        &dir.join("work").join(SETUP_STATE_FILE_NAME),
        &dir.join("game"),
    )
}

#[test]
fn a_profile_without_the_opt_in_cannot_skip_setup() {
    let dir = scratch("off");
    let mut launcher = launcher_for(&STEPS_SOLO_GAME, &dir);
    assert!(launcher.game_setup.needs_setup());
    launcher.skip_setup_in(&dir.join("work"));
    assert!(launcher.game_setup.needs_setup());
    assert!(!launcher.game_setup.take_launch());
    assert!(saved_in(&dir).done_ids().is_empty());
}

#[test]
fn a_profile_with_the_opt_in_marks_the_remaining_steps_done_and_launches() {
    let dir = scratch("on");
    let mut launcher = launcher_for(&SKIPPABLE_SOLO_GAME, &dir);
    assert!(launcher.game_setup.needs_setup());
    launcher.skip_setup_in(&dir.join("work"));
    assert!(!launcher.game_setup.needs_setup());
    assert_eq!(launcher.game_setup.phase(), SetupPhase::Completed);
    assert_eq!(launcher.game_setup.rows()[0].state, StepState::Done);
    assert!(launcher.game_setup.take_launch());
    assert_eq!(saved_in(&dir).done_ids(), vec!["warm".to_owned()]);
    let later = launcher_for(&SKIPPABLE_SOLO_GAME, &dir);
    assert!(!later.game_setup.needs_setup());
}

#[test]
fn the_gui_and_the_self_check_agree_on_a_completed_state() {
    let dir = scratch("agree");
    let mut gui = launcher_for(&SKIPPABLE_SOLO_GAME, &dir);
    let before = launcher_for(&SKIPPABLE_SOLO_GAME, &dir)
        .self_check()
        .render();
    assert!(before.contains("MISS Warm up"), "{before}");
    gui.skip_setup_in(&dir.join("work"));
    let checker = launcher_for(&SKIPPABLE_SOLO_GAME, &dir);
    let after = checker.self_check().render();
    assert!(!after.contains("MISS Warm up"), "{after}");
    assert!(after.contains("Warm up"), "{after}");
    assert_eq!(gui.game_setup.rows(), checker.game_setup.rows());
}

use std::path::PathBuf;

use kindred_launcher::home::{GameCard, card_view};
use kindred_launcher::launcher::Screen;
use kindred_launcher_core::install::ModStatus;
use kindred_launcher_core::steam::GameInstall;

use crate::one_game::{SOLO_GAME, SoloGame, solo_launcher};

const SCRATCH_DIR: &str = "../../target/test-scratch/kindred_launcher/card_setup";

fn card_with_game(needs_setup: bool) -> GameCard<SoloGame> {
    let game_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(SCRATCH_DIR);
    std::fs::create_dir_all(&game_dir).expect("scratch dir is creatable");
    std::fs::write(game_dir.join("SoloGame.exe"), b"MZ").expect("exe is writable");
    GameCard {
        profile: &SOLO_GAME,
        install: Some(GameInstall {
            profile: &SOLO_GAME,
            steamapps_dir: game_dir.clone(),
            game_dir,
            proton_prefix: None,
        }),
        dll_source: None,
        mod_status: ModStatus::NotInstalled,
        installed_build: None,
        ready_build: None,
        exe_supported: true,
        needs_setup,
        other_mod_files: Vec::new(),
    }
}

#[test]
fn a_found_game_that_needs_setup_cannot_play_yet() {
    let view = card_view(&card_with_game(true), None);
    assert!(view.needs_setup);
    assert!(!view.play_enabled);
    assert!(!view.greyed_out);
}

#[test]
fn a_found_game_that_is_set_up_can_play() {
    let view = card_view(&card_with_game(false), None);
    assert!(!view.needs_setup);
    assert!(view.play_enabled);
}

#[test]
fn play_goes_to_the_setup_page_only_while_setup_is_needed() {
    let mut launcher = solo_launcher();
    launcher.cards = vec![card_with_game(true)];
    assert!(launcher.route_play_to_setup(&SOLO_GAME));
    assert_eq!(launcher.screen, Screen::Game);
    let mut ready = solo_launcher();
    ready.cards = vec![card_with_game(false)];
    assert!(!ready.route_play_to_setup(&SOLO_GAME));
    assert_eq!(ready.screen, Screen::Home);
}

#[test]
fn a_payload_game_with_its_files_in_place_is_current_without_a_sibling_dll() {
    use kindred_launcher::home::status_with_payload;
    assert_eq!(
        status_with_payload(ModStatus::Outdated, true, false),
        ModStatus::Current
    );
    assert_eq!(
        status_with_payload(ModStatus::Outdated, true, true),
        ModStatus::Outdated
    );
    assert_eq!(
        status_with_payload(ModStatus::Outdated, false, false),
        ModStatus::Outdated
    );
    assert_eq!(
        status_with_payload(ModStatus::Foreign, true, false),
        ModStatus::Foreign
    );
    assert_eq!(
        status_with_payload(ModStatus::NotInstalled, true, false),
        ModStatus::NotInstalled
    );
}

#[test]
fn a_payload_game_ignores_a_sibling_dll_completely() {
    use kindred_launcher::home::dll_source_for;
    let sibling = Some(PathBuf::from("dinput8.dll"));
    let cached = Some(PathBuf::from("cache/dinput8.dll"));
    assert_eq!(dll_source_for(true, sibling.clone(), None), None);
    assert_eq!(
        dll_source_for(true, sibling.clone(), cached.clone()),
        cached
    );
    assert_eq!(dll_source_for(false, sibling.clone(), None), sibling);
}

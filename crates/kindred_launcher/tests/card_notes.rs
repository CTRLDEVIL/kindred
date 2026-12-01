use std::path::PathBuf;

use kindred_launcher::home::{ExeGuard, GameCard, card_notes, exe_guard};
use kindred_launcher_core::install::ModStatus;
use kindred_launcher_core::steam::GameInstall;

use crate::one_game::{SOLO_GAME, SoloGame};

const SCRATCH_DIR: &str = "../../target/test-scratch/kindred_launcher/card_notes";
const APP_NAME: &str = "Solo Together";

fn found_card(exe_supported: bool, mod_status: ModStatus, other: &[&str]) -> GameCard<SoloGame> {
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
        mod_status,
        installed_build: None,
        ready_build: None,
        exe_supported,
        needs_setup: false,
        other_mod_files: other.iter().map(|name| (*name).to_owned()).collect(),
    }
}

#[test]
fn a_known_game_exe_is_clear_and_a_changed_one_blocks_coop() {
    assert_eq!(exe_guard(true, Some("abc12345")), ExeGuard::Clear);
    assert!(!ExeGuard::Clear.blocks_coop());
    assert_eq!(exe_guard(false, None), ExeGuard::GameChanged);
    assert_eq!(
        exe_guard(false, Some("abc12345")),
        ExeGuard::GameChangedUpdateKnown("abc12345".to_owned())
    );
    assert!(ExeGuard::GameChanged.blocks_coop());
}

#[test]
fn the_changed_game_note_names_the_app_and_a_ready_build() {
    let note = ExeGuard::GameChangedUpdateKnown("abc12345".to_owned())
        .note(APP_NAME)
        .expect("a note");
    assert!(note.contains("since this Solo Together build was made"));
    assert!(note.contains("A newer build is ready (abc12345)"));
    assert!(
        ExeGuard::GameChanged
            .note(APP_NAME)
            .expect("a note")
            .ends_with("Check for a launcher update.")
    );
    assert_eq!(ExeGuard::Clear.note(APP_NAME), None);
}

#[test]
fn a_changed_game_offers_play_without_coop() {
    let notes = card_notes(&found_card(false, ModStatus::Current, &[]), None, APP_NAME);
    assert!(notes.play_without_coop);
    assert!(notes.exe_guard_note.is_some());
    let clear = card_notes(&found_card(true, ModStatus::Current, &[]), None, APP_NAME);
    assert_eq!(clear.exe_guard_note, None);
    assert!(!clear.play_without_coop);
}

#[test]
fn a_foreign_file_at_the_loader_name_gets_its_own_note_and_is_not_listed_twice() {
    let notes = card_notes(
        &found_card(true, ModStatus::Foreign, &["solo_loader.dll"]),
        None,
        APP_NAME,
    );
    assert!(
        notes
            .foreign_loader_note
            .expect("a note")
            .contains("(solo_loader.dll)")
    );
    assert_eq!(notes.other_mod_files_note, None);
}

#[test]
fn other_proxy_dlls_in_the_folder_are_named() {
    let notes = card_notes(
        &found_card(true, ModStatus::Current, &["dxgi.dll", "winmm.dll"]),
        None,
        APP_NAME,
    );
    assert_eq!(
        notes.other_mod_files_note.as_deref(),
        Some(
            "Another mod's file is in the game folder: dxgi.dll, winmm.dll. Mods that load the same way can stop Solo Together working."
        )
    );
    assert_eq!(notes.foreign_loader_note, None);
}

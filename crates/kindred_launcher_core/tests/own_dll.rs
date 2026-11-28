use kindred_launcher_core::install::{
    DllOrigin, InstallError, InstallOutcome, Ledger, ModStatus, install_dll, loader_dll_origin,
    mod_status,
};

use crate::made_up_game::{MADE_UP_GAME, OTHER_GAME};

const OTHER_BUILD_DLL: &[u8] = b"MZ pad\0KINDRED-HOOK\0made-up\0old1234\0 tail";
const NEW_BUILD_DLL: &[u8] = b"MZ pad\0KINDRED-HOOK\0made-up\0new5678\0 tail";
const OTHER_GAME_DLL: &[u8] = b"MZ pad\0KINDRED-HOOK\0other\0new5678\0 tail";
const FOREIGN_DLL: &[u8] = b"MZ somebody else's dinput8 proxy";

struct Fixture {
    game_dir: std::path::PathBuf,
    source: std::path::PathBuf,
    ledger: Ledger,
}

fn fixture(name: &str, installed: &[u8]) -> Fixture {
    let root = crate::scratch::fresh_dir(name);
    let game_dir = root.join("game");
    std::fs::create_dir_all(&game_dir).expect("game dir");
    std::fs::write(game_dir.join("loader.dll"), installed).expect("installed dll");
    let source = root.join("made_up_hook.dll");
    std::fs::write(&source, NEW_BUILD_DLL).expect("source dll");
    Fixture {
        game_dir,
        source,
        ledger: Ledger::new(&root.join("ledger.txt")),
    }
}

#[test]
fn our_dll_of_another_build_is_replaced_and_backed_up() {
    let fixture = fixture("own_dll_other_build", OTHER_BUILD_DLL);
    let outcome = install_dll(
        &MADE_UP_GAME,
        &fixture.game_dir,
        &fixture.source,
        &fixture.ledger,
    );
    assert!(matches!(outcome, Ok(InstallOutcome::Updated)));
    assert_eq!(
        std::fs::read(fixture.game_dir.join("loader.dll")).unwrap(),
        NEW_BUILD_DLL
    );
    assert_eq!(
        std::fs::read(fixture.game_dir.join("loader.dll.old")).unwrap(),
        OTHER_BUILD_DLL
    );
}

#[test]
fn our_dll_of_another_build_shows_as_outdated_and_ours() {
    let fixture = fixture("own_dll_status", OTHER_BUILD_DLL);
    assert_eq!(
        mod_status(
            &MADE_UP_GAME,
            &fixture.game_dir,
            Some(&fixture.source),
            &fixture.ledger
        ),
        ModStatus::Outdated
    );
    assert_eq!(
        loader_dll_origin(&MADE_UP_GAME, &fixture.game_dir),
        Some(DllOrigin::Ours {
            build_commit: "old1234".to_owned()
        })
    );
}

#[test]
fn a_dll_without_the_marker_is_refused_and_untouched() {
    let fixture = fixture("own_dll_foreign", FOREIGN_DLL);
    let outcome = install_dll(
        &MADE_UP_GAME,
        &fixture.game_dir,
        &fixture.source,
        &fixture.ledger,
    );
    assert!(matches!(outcome, Err(InstallError::ForeignFileInTheWay)));
    assert_eq!(
        std::fs::read(fixture.game_dir.join("loader.dll")).unwrap(),
        FOREIGN_DLL
    );
    assert_eq!(
        loader_dll_origin(&MADE_UP_GAME, &fixture.game_dir),
        Some(DllOrigin::Foreign)
    );
}

#[test]
fn a_marker_of_another_game_is_refused() {
    let fixture = fixture("own_dll_other_game", OTHER_GAME_DLL);
    let outcome = install_dll(
        &MADE_UP_GAME,
        &fixture.game_dir,
        &fixture.source,
        &fixture.ledger,
    );
    assert!(matches!(outcome, Err(InstallError::ForeignFileInTheWay)));
    assert_eq!(
        loader_dll_origin(&MADE_UP_GAME, &fixture.game_dir),
        Some(DllOrigin::Foreign)
    );
    assert!(
        loader_dll_origin(&OTHER_GAME, &fixture.game_dir)
            .unwrap()
            .is_ours()
    );
}

#[test]
fn describe_names_the_build_or_foreign() {
    let ours = DllOrigin::Ours {
        build_commit: "abc".to_owned(),
    };
    assert_eq!(ours.describe(), "ours (build abc)");
    assert_eq!(DllOrigin::Foreign.describe(), "foreign");
}

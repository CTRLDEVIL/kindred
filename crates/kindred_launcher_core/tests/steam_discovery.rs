use std::path::{Path, PathBuf};

use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::{
    candidate_steam_roots, find_game, install_from_game_dir, parse_reg_query_value,
};

use crate::made_up_game::{GAME_FOLDER, MADE_UP_GAME, OTHER_GAME};
use crate::scratch::fresh_dir;
use kindred_launcher_core::GameProfile;

fn write_manifest(profile: &dyn GameProfile, library: &Path) {
    let steamapps = library.join("steamapps");
    std::fs::create_dir_all(steamapps.join("common").join(GAME_FOLDER)).unwrap();
    std::fs::write(
        steamapps.join(format!("appmanifest_{}.acf", profile.steam_app_id())),
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\"{}\"\n\t\"installdir\"\t\"{GAME_FOLDER}\"\n}}\n",
            profile.steam_app_id()
        ),
    )
    .unwrap();
}

fn write_library_list(steam_root: &Path, libraries: &[&Path]) {
    let steamapps = steam_root.join("steamapps");
    std::fs::create_dir_all(&steamapps).unwrap();
    let mut text = String::from("\"libraryfolders\"\n{\n");
    for (index, library) in libraries.iter().enumerate() {
        text.push_str(&format!(
            "\t\"{index}\"\n\t{{\n\t\t\"path\"\t\"{}\"\n\t}}\n",
            library.display()
        ));
    }
    text.push_str("}\n");
    std::fs::write(steamapps.join("libraryfolders.vdf"), text).unwrap();
}

#[test]
fn game_in_a_second_library_is_found_through_the_library_list() {
    let base = fresh_dir("second_library");
    let steam_root = base.join("Steam");
    let other = base.join("Other");
    write_library_list(&steam_root, &[&steam_root, &other]);
    write_manifest(&MADE_UP_GAME, &other);
    let found = find_game(&MADE_UP_GAME, &[steam_root]).expect("game is found");
    assert_eq!(
        found.game_dir,
        other.join("steamapps/common").join(GAME_FOLDER)
    );
    assert_eq!(found.proton_prefix, None);
}

#[test]
fn proton_prefix_is_reported_only_when_it_exists() {
    let base = fresh_dir("proton_prefix");
    let steam_root = base.join("Steam");
    write_library_list(&steam_root, &[&steam_root]);
    write_manifest(&MADE_UP_GAME, &steam_root);
    let prefix = steam_root
        .join("steamapps/compatdata")
        .join(MADE_UP_GAME.steam_app_id())
        .join("pfx");
    std::fs::create_dir_all(&prefix).unwrap();
    let found = find_game(&MADE_UP_GAME, &[steam_root]).expect("game is found");
    assert_eq!(found.proton_prefix, Some(prefix));
}

#[test]
fn missing_manifest_means_not_found() {
    let base = fresh_dir("no_manifest");
    let steam_root = base.join("Steam");
    write_library_list(&steam_root, &[&steam_root]);
    assert_eq!(find_game(&MADE_UP_GAME, &[steam_root]), None);
}

#[test]
fn a_manifest_without_its_game_folder_means_not_found() {
    let base = fresh_dir("no_game_folder");
    let steam_root = base.join("Steam");
    write_manifest(&MADE_UP_GAME, &steam_root);
    std::fs::remove_dir_all(steam_root.join("steamapps/common").join(GAME_FOLDER)).unwrap();
    assert_eq!(find_game(&MADE_UP_GAME, &[steam_root]), None);
}

#[test]
fn manual_game_folder_gets_its_steamapps_folder_derived() {
    let game_dir = PathBuf::from("/lib/steamapps/common/Game");
    let install = install_from_game_dir(&MADE_UP_GAME, &game_dir);
    assert_eq!(install.steamapps_dir, PathBuf::from("/lib/steamapps"));
    assert_eq!(install.game_dir, game_dir);
}

#[test]
fn linux_candidates_cover_native_flatpak_and_snap() {
    let roots = candidate_steam_roots(Some(Path::new("/home/u")), None);
    let has = |suffix: &str| roots.iter().any(|root| root.ends_with(suffix));
    assert!(has(".steam/steam"));
    assert!(has(".local/share/Steam"));
    assert!(has("com.valvesoftware.Steam/.local/share/Steam"));
    assert!(has("snap/steam/common/.local/share/Steam"));
}

#[test]
fn registry_path_comes_first_among_candidates() {
    let roots = candidate_steam_roots(Some(Path::new("/home/u")), Some("C:\\Steam"));
    assert_eq!(roots.first(), Some(&PathBuf::from("C:\\Steam")));
}

#[test]
fn reg_query_output_gives_the_steam_path() {
    let output = "\r\nHKEY_CURRENT_USER\\Software\\Valve\\Steam\r\n    SteamPath    REG_SZ    c:/program files (x86)/steam\r\n\r\n";
    assert_eq!(
        parse_reg_query_value(output).as_deref(),
        Some("c:/program files (x86)/steam")
    );
    assert_eq!(parse_reg_query_value("ERROR: not found"), None);
}

#[test]
fn a_library_holding_another_game_is_not_mistaken_for_this_one() {
    let base = fresh_dir("other_game_only");
    let steam_root = base.join("Steam");
    write_library_list(&steam_root, &[&steam_root]);
    write_manifest(&OTHER_GAME, &steam_root);
    assert_eq!(
        find_game(&MADE_UP_GAME, std::slice::from_ref(&steam_root)),
        None
    );
    let found = find_game(&OTHER_GAME, &[steam_root]).expect("the other game is found");
    assert_eq!(found.profile.game_id(), "other");
}

#[test]
fn two_games_in_one_library_are_each_found_with_their_own_compat_folder() {
    let base = fresh_dir("two_games");
    let steam_root = base.join("Steam");
    write_library_list(&steam_root, &[&steam_root]);
    write_manifest(&MADE_UP_GAME, &steam_root);
    write_manifest(&OTHER_GAME, &steam_root);
    let first = find_game(&MADE_UP_GAME, std::slice::from_ref(&steam_root)).unwrap();
    let second = find_game(&OTHER_GAME, &[steam_root]).unwrap();
    assert!(
        first
            .proton_compat_dir(&Settings::default())
            .unwrap()
            .ends_with("compatdata/424242")
    );
    assert!(
        second
            .proton_compat_dir(&Settings::default())
            .unwrap()
            .ends_with("compatdata/515151")
    );
}

#[test]
fn a_game_with_two_exes_is_present_when_either_exe_is_there() {
    let base = fresh_dir("two_exes");
    let steam_root = base.join("Steam");
    write_library_list(&steam_root, &[&steam_root]);
    write_manifest(&MADE_UP_GAME, &steam_root);
    let found = find_game(&MADE_UP_GAME, &[steam_root]).unwrap();
    assert!(!found.exe_present());
    assert_eq!(found.exe_path(), found.game_dir.join("MadeUp.exe"));
    std::fs::write(found.game_dir.join("MadeUpCompat.exe"), b"x").unwrap();
    assert!(found.exe_present());
    assert_eq!(found.exe_path(), found.game_dir.join("MadeUpCompat.exe"));
    std::fs::write(found.game_dir.join("MadeUp.exe"), b"x").unwrap();
    assert_eq!(found.exe_path(), found.game_dir.join("MadeUp.exe"));
}

#[derive(Debug)]
struct NoSteamGame;

static NO_STEAM_GAME: NoSteamGame = NoSteamGame;

impl GameProfile for NoSteamGame {
    fn game_id(&self) -> &'static str {
        MADE_UP_GAME.game_id()
    }

    fn display_name(&self) -> &'static str {
        MADE_UP_GAME.display_name()
    }

    fn steam_app_id(&self) -> &'static str {
        MADE_UP_GAME.steam_app_id()
    }

    fn install_folder_name(&self) -> &'static str {
        GAME_FOLDER
    }

    fn exe_names(&self) -> &'static [&'static str] {
        MADE_UP_GAME.exe_names()
    }

    fn supported_exe_builds(&self) -> &'static [kindred_hook::build_gate::PeIdentity] {
        &[]
    }

    fn loader_dll_name(&self) -> &'static str {
        MADE_UP_GAME.loader_dll_name()
    }

    fn hook_dll_name(&self) -> &'static str {
        MADE_UP_GAME.hook_dll_name()
    }

    fn env_prefixes(&self) -> kindred_wire::EnvPrefixes {
        MADE_UP_GAME.env_prefixes()
    }

    fn link_files(&self) -> kindred_hook::net::LinkFiles {
        MADE_UP_GAME.link_files()
    }

    fn uses_steam(&self) -> bool {
        false
    }

    fn supports_install(&self) -> bool {
        false
    }
}

#[test]
fn a_game_without_steam_is_never_searched_for_in_a_library() {
    let base = fresh_dir("no_steam");
    let steam_root = base.join("Steam");
    write_library_list(&steam_root, &[&steam_root]);
    write_manifest(&NO_STEAM_GAME, &steam_root);
    assert!(find_game(&NO_STEAM_GAME, &[steam_root]).is_none());
}

#[test]
fn a_game_without_steam_is_taken_from_the_picked_folder_with_no_prefix() {
    let base = fresh_dir("no_steam_picked");
    let game_dir = base.join("games/mine");
    std::fs::create_dir_all(base.join("games/compatdata/424242/pfx")).unwrap();
    std::fs::create_dir_all(&game_dir).unwrap();
    let found = install_from_game_dir(&NO_STEAM_GAME, &game_dir);
    assert_eq!(found.game_dir, game_dir);
    assert_eq!(found.proton_prefix, None);
}

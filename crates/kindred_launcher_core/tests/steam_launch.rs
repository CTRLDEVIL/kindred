use std::ffi::OsString;

use kindred_launcher_core::install::steam_run_url;
use kindred_launcher_core::second_copy::steam_game_command;
use kindred_launcher_core::steam::GameInstall;

use crate::made_up_game::MADE_UP_GAME;
use crate::scratch::fresh_dir;

fn args() -> Vec<String> {
    ["+loadgame", "3", "+fromGameRestart"]
        .map(str::to_owned)
        .to_vec()
}

#[test]
fn the_steam_game_starts_its_exe_directly_with_the_app_id() {
    let game_dir = fresh_dir("steam_launch");
    let game = GameInstall {
        profile: &MADE_UP_GAME,
        steamapps_dir: game_dir.clone(),
        game_dir,
        proton_prefix: None,
    };
    let command = steam_game_command(&game, &args());
    assert_eq!(command.program, game.exe_path());
    assert_eq!(
        command.args,
        args().into_iter().map(OsString::from).collect::<Vec<_>>()
    );
    assert_eq!(command.current_dir, game.game_dir);
    for name in ["SteamAppId", "SteamGameId"] {
        assert!(
            command
                .envs
                .contains(&(name.to_owned(), "424242".to_owned()))
        );
    }
}

#[test]
fn the_steam_run_url_encodes_plus_and_spaces() {
    assert_eq!(
        steam_run_url("424242", &args()),
        "steam://run/424242//%2Bloadgame%203%20%2BfromGameRestart"
    );
    assert_eq!(steam_run_url("424242", &[]), "steam://run/424242//");
}

#[test]
fn only_a_launcher_inside_a_cargo_target_folder_keeps_itself_on_update() {
    use kindred_launcher_core::update::runs_from_cargo_target_dir;
    use std::path::Path;
    assert!(runs_from_cargo_target_dir(Path::new(
        "/home/dev/kindred/target/debug/launcher"
    )));
    assert!(runs_from_cargo_target_dir(Path::new(
        r"C:\src\kindred\target\x86_64-pc-windows-msvc\debug\launcher.exe"
    )));
    assert!(!runs_from_cargo_target_dir(Path::new(
        r"C:\Users\friend\Downloads\launcher.exe"
    )));
    assert!(!runs_from_cargo_target_dir(Path::new(
        "/home/friend/.local/share/app/launcher/launcher"
    )));
}

#[test]
fn any_folder_under_a_cargo_cache_tag_counts_as_a_target_dir() {
    use kindred_launcher_core::update::runs_from_cargo_target_dir;
    let root = std::env::temp_dir().join(format!("kindred_cache_tag_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let build = root.join("build-targets").join("repo");
    std::fs::create_dir_all(build.join("debug")).expect("target dir creates");
    let exe = build.join("debug").join("launcher");
    assert!(!runs_from_cargo_target_dir(&exe));
    std::fs::write(
        build.join("CACHEDIR.TAG"),
        "Signature: 8a477f597d28d172789f06886806bc55\n# This file is a cache directory tag created by cargo.\n",
    )
    .expect("tag writes");
    assert!(runs_from_cargo_target_dir(&exe));
    std::fs::write(build.join("CACHEDIR.TAG"), "Signature: something-else\n").expect("tag writes");
    assert!(!runs_from_cargo_target_dir(&exe));
    let _ = std::fs::remove_dir_all(&root);
}

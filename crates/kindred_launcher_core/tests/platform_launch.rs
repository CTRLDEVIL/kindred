use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::LazyLock;

use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::{CustomLaunch, LaunchMethod, PlatformLaunch, native_exe};
use kindred_launcher_core::second_copy::custom_command;
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;
use kindred_wire::EnvPrefixes;

use crate::made_up_game::MADE_UP_GAME;
use crate::scratch::fresh_dir;

static PER_PLATFORM: LazyLock<PlatformLaunch> = LazyLock::new(|| {
    let mut linux = CustomLaunch::new("umu-run");
    linux.args = ["{exe}", "play", "--root", "{game_dir}"]
        .map(str::to_owned)
        .to_vec();
    linux.env = vec![("WINEPREFIX".to_owned(), "{game_dir}/prefix".to_owned())];
    linux.prefix_dir = Some("{game_dir}/prefix".to_owned());
    PlatformLaunch {
        windows: native_exe(&["play", "--root", "{game_dir}"], &[("HOME_FLAG", "1")]),
        linux: LaunchMethod::Custom(linux),
    }
});

#[derive(Debug)]
struct PerPlatformGame;

static PER_PLATFORM_GAME: PerPlatformGame = PerPlatformGame;

impl GameProfile for PerPlatformGame {
    fn game_id(&self) -> &'static str {
        "per-platform"
    }

    fn display_name(&self) -> &'static str {
        "Per Platform"
    }

    fn steam_app_id(&self) -> &'static str {
        ""
    }

    fn install_folder_name(&self) -> &'static str {
        "Per Platform"
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["game.exe"]
    }

    fn supported_exe_builds(&self) -> &'static [PeIdentity] {
        &[]
    }

    fn loader_dll_name(&self) -> &'static str {
        MADE_UP_GAME.loader_dll_name()
    }

    fn hook_dll_name(&self) -> &'static str {
        MADE_UP_GAME.hook_dll_name()
    }

    fn env_prefixes(&self) -> EnvPrefixes {
        MADE_UP_GAME.env_prefixes()
    }

    fn link_files(&self) -> LinkFiles {
        MADE_UP_GAME.link_files()
    }

    fn launch_method(&self, _settings: &Settings) -> LaunchMethod {
        PER_PLATFORM.current()
    }
}

fn install() -> GameInstall<PerPlatformGame> {
    let game_dir = fresh_dir("platform_launch");
    GameInstall {
        profile: &PER_PLATFORM_GAME,
        steamapps_dir: game_dir.clone(),
        game_dir,
        proton_prefix: None,
    }
}

fn custom_of(method: LaunchMethod) -> CustomLaunch {
    match method {
        LaunchMethod::Custom(custom) => custom,
        LaunchMethod::SteamProton => panic!("expected a custom launch"),
    }
}

#[test]
fn windows_runs_the_game_exe_itself_with_its_args() {
    let game = install();
    let dir = game.game_dir.to_string_lossy().into_owned();
    let custom = custom_of(PER_PLATFORM.method_for(true));
    let command = custom_command(&game, &custom, &Settings::default(), Vec::new());
    assert_eq!(command.program, game.exe_path());
    assert_eq!(
        command.args,
        vec![
            OsString::from("play"),
            OsString::from("--root"),
            OsString::from(dir)
        ]
    );
    assert_eq!(command.current_dir, game.game_dir);
    assert!(
        command
            .envs
            .contains(&("HOME_FLAG".to_owned(), "1".to_owned()))
    );
}

#[test]
fn linux_runs_the_game_through_umu_with_its_env() {
    let game = install();
    let dir = game.game_dir.to_string_lossy().into_owned();
    let custom = custom_of(PER_PLATFORM.method_for(false));
    let command = custom_command(&game, &custom, &Settings::default(), Vec::new());
    assert_eq!(command.program, PathBuf::from("umu-run"));
    assert_eq!(command.args[0], OsString::from(format!("{dir}/game.exe")));
    assert!(
        command
            .envs
            .contains(&("WINEPREFIX".to_owned(), format!("{dir}/prefix")))
    );
}

#[test]
fn the_profile_picks_the_method_of_the_platform_it_runs_on() {
    assert_eq!(
        PER_PLATFORM_GAME.launch_method(&Settings::default()),
        PER_PLATFORM.method_for(cfg!(windows))
    );
}

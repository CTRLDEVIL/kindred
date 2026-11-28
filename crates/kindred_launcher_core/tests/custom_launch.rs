use std::ffi::OsString;
use std::path::PathBuf;
use std::sync::LazyLock;

use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::{CustomLaunch, LaunchMethod, WorkingDir};
use kindred_launcher_core::second_copy::build_command;
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;
use kindred_wire::EnvPrefixes;

use crate::made_up_game::{MADE_UP_GAME, OTHER_GAME};
use crate::scratch::fresh_dir;

const PREFIX_TEMPLATE: &str = "{game_dir}/prefix";

#[derive(Debug)]
struct CustomGame {
    working_dir: WorkingDir,
}

static IN_GAME_DIR: LazyLock<CustomGame> = LazyLock::new(|| CustomGame {
    working_dir: WorkingDir::GameDir,
});

static IN_FIXED_DIR: LazyLock<CustomGame> = LazyLock::new(|| CustomGame {
    working_dir: WorkingDir::Path("/opt/runner".to_owned()),
});

impl GameProfile for CustomGame {
    fn game_id(&self) -> &'static str {
        "custom"
    }

    fn display_name(&self) -> &'static str {
        "Custom"
    }

    fn steam_app_id(&self) -> &'static str {
        ""
    }

    fn install_folder_name(&self) -> &'static str {
        "Custom"
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["custom.exe"]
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

    fn uses_steam(&self) -> bool {
        false
    }

    fn launch_method(&self, _settings: &Settings) -> LaunchMethod {
        let mut custom = CustomLaunch::new("umu-run");
        custom.args = ["{exe}", "play", "--root", "{game_dir}"]
            .map(str::to_owned)
            .to_vec();
        custom.env = vec![
            ("WINEPREFIX".to_owned(), "{game_dir}/prefix".to_owned()),
            ("SOLO_FLAG".to_owned(), "1".to_owned()),
        ];
        custom.working_dir = self.working_dir.clone();
        custom.prefix_dir = Some(PREFIX_TEMPLATE.to_owned());
        LaunchMethod::Custom(custom)
    }
}

fn install_of(profile: &'static CustomGame, name: &str) -> GameInstall<CustomGame> {
    let game_dir = fresh_dir(name);
    std::fs::write(game_dir.join("custom.exe"), b"MZ").unwrap();
    GameInstall {
        profile,
        steamapps_dir: game_dir.clone(),
        game_dir,
        proton_prefix: None,
    }
}

#[test]
fn a_custom_launch_builds_the_templated_command_without_steam() {
    let game = install_of(&IN_GAME_DIR, "custom_command");
    let command =
        build_command(&game, &Settings::default(), 7000, "host", None, None, None).unwrap();
    let dir = game.game_dir.to_string_lossy().into_owned();
    assert_eq!(command.program, PathBuf::from("umu-run"));
    assert_eq!(
        command.args,
        vec![
            OsString::from(format!("{dir}/custom.exe")),
            OsString::from("play"),
            OsString::from("--root"),
            OsString::from(dir.clone()),
        ]
    );
    assert_eq!(command.current_dir, game.game_dir);
    assert!(
        command
            .envs
            .contains(&("WINEPREFIX".to_owned(), format!("{dir}/prefix")))
    );
    assert!(
        command
            .envs
            .contains(&("SOLO_FLAG".to_owned(), "1".to_owned()))
    );
    assert!(command.envs.iter().any(|(name, _)| name == "MADEUP_LINK"));
    assert!(
        command
            .envs
            .iter()
            .all(|(name, _)| !name.starts_with("STEAM"))
    );
}

#[test]
fn a_custom_launch_can_run_in_a_fixed_working_dir() {
    let game = install_of(&IN_FIXED_DIR, "custom_fixed_dir");
    let command =
        build_command(&game, &Settings::default(), 7000, "host", None, None, None).unwrap();
    assert_eq!(command.current_dir, PathBuf::from("/opt/runner"));
}

#[test]
fn a_custom_game_has_a_prefix_but_no_steam_compat_folder() {
    let game = install_of(&IN_GAME_DIR, "custom_prefix");
    assert_eq!(game.proton_compat_dir(&Settings::default()), None);
    assert_eq!(
        game.prefix_dir(&Settings::default()),
        Some(game.game_dir.join("prefix"))
    );
}

#[test]
fn a_steam_game_keeps_its_compat_folder_as_its_prefix() {
    let game = GameInstall {
        profile: &OTHER_GAME,
        game_dir: PathBuf::from("/lib/steamapps/common/Other"),
        steamapps_dir: PathBuf::from("/lib/steamapps"),
        proton_prefix: None,
    };
    let compat = PathBuf::from("/lib/steamapps/compatdata/515151");
    assert_eq!(
        game.proton_compat_dir(&Settings::default()),
        Some(compat.clone())
    );
    assert_eq!(game.prefix_dir(&Settings::default()), Some(compat));
}

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::mpsc;

use kindred_hook::build_gate::PeIdentity;
use kindred_hook::net::LinkFiles;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::{CustomLaunch, LaunchMethod, LaunchWrapper, ProtonChoice};
use kindred_launcher_core::proton::{
    GAME_ID_ENV, MANGOHUD_ENV, PROTON_LOG_ENV, PROTON_PATH_ENV, UMU_LATEST_PROTON, UMU_PROGRAM,
    WINE_PREFIX_ENV, WrapperContext, environ_uses_compat_dir, find_proton_builds,
};
use kindred_launcher_core::second_copy::{build_command, custom_command};
use kindred_launcher_core::settings::{
    MANGOHUD_SETTING_ID, PROTON_LOG_SETTING_ID, SettingField, SettingValue, Settings,
};
use kindred_launcher_core::setup::{
    CommandWrapper, LogLevel, Reporter, SetupContext, SetupEvent, run_command,
};
use kindred_launcher_core::steam::GameInstall;
use kindred_wire::EnvPrefixes;

use crate::made_up_game::MADE_UP_GAME;
use crate::scratch::fresh_dir;
use crate::setup_support::{command_spec, context_in};

const GAME_ID: &str = "umu-424242";
const LEVEL_SETTING_ID: &str = "level";

#[derive(Debug)]
struct WrappedGame {
    proton: ProtonChoice,
}

impl GameProfile for WrappedGame {
    fn game_id(&self) -> &'static str {
        "wrapped"
    }

    fn display_name(&self) -> &'static str {
        "Wrapped"
    }

    fn steam_app_id(&self) -> &'static str {
        ""
    }

    fn install_folder_name(&self) -> &'static str {
        "Wrapped"
    }

    fn exe_names(&self) -> &'static [&'static str] {
        &["wrapped.exe"]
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

    fn settings(&self) -> Vec<SettingField> {
        vec![
            SettingField::text(LEVEL_SETTING_ID, "Level", "easy"),
            SettingField::bool(PROTON_LOG_SETTING_ID, "Proton log", false),
            SettingField::bool(MANGOHUD_SETTING_ID, "MangoHud", false),
        ]
    }

    fn launch_method(&self, settings: &Settings) -> LaunchMethod {
        let mut custom = CustomLaunch::new("{exe}");
        custom.args = vec![
            "--level".to_owned(),
            settings
                .text(LEVEL_SETTING_ID)
                .unwrap_or_default()
                .to_owned(),
        ];
        custom.env = vec![("OWN_FLAG".to_owned(), "1".to_owned())];
        custom.prefix_dir = Some("{game_dir}/prefix".to_owned());
        custom.wrapper = LaunchWrapper::Umu {
            proton: self.proton.clone(),
            game_id: GAME_ID.to_owned(),
        };
        LaunchMethod::Custom(custom)
    }
}

fn fake_proton(root: &Path, relative: &str) -> PathBuf {
    let dir = root.join(relative);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("proton"), b"#!/bin/sh\n").unwrap();
    dir
}

fn install_of(profile: &'static WrappedGame, name: &str) -> GameInstall<WrappedGame> {
    let game_dir = fresh_dir(name);
    std::fs::write(game_dir.join("wrapped.exe"), b"MZ").unwrap();
    GameInstall {
        profile,
        steamapps_dir: game_dir.clone(),
        game_dir,
        proton_prefix: None,
    }
}

fn settings_with(level: &str, proton_log: bool, mangohud: bool) -> Settings {
    let profile = WrappedGame {
        proton: ProtonChoice::Discover,
    };
    let stored = BTreeMap::from([
        (
            LEVEL_SETTING_ID.to_owned(),
            SettingValue::Text(level.to_owned()),
        ),
        (
            PROTON_LOG_SETTING_ID.to_owned(),
            SettingValue::Bool(proton_log),
        ),
        (MANGOHUD_SETTING_ID.to_owned(), SettingValue::Bool(mangohud)),
    ]);
    Settings::resolve(&profile.settings(), &stored, "/home/u", None)
}

fn env_of<'a>(envs: &'a [(String, String)], name: &str) -> Option<&'a str> {
    envs.iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

fn names_of(envs: &[(String, String)]) -> Vec<&str> {
    envs.iter().map(|(key, _)| key.as_str()).collect()
}

fn custom_of(method: LaunchMethod) -> CustomLaunch {
    match method {
        LaunchMethod::Custom(custom) => custom,
        LaunchMethod::SteamProton => panic!("expected a custom launch"),
    }
}

#[cfg(unix)]
#[test]
fn linux_runs_the_program_through_umu_with_kindreds_env_and_then_the_games() {
    let proton = fake_proton(&fresh_dir("umu_proton"), "GE-Proton9-5");
    let profile: &'static WrappedGame = Box::leak(Box::new(WrappedGame {
        proton: ProtonChoice::Path(proton.display().to_string()),
    }));
    let game = install_of(profile, "umu_command");
    let settings = settings_with("hard", false, false);
    let command = build_command(&game, &settings, 7000, "host", None, None, None).unwrap();
    let dir = game.game_dir.to_string_lossy().into_owned();
    assert_eq!(command.program, PathBuf::from(UMU_PROGRAM));
    assert_eq!(
        command.args,
        vec![
            OsString::from(format!("{dir}/wrapped.exe")),
            OsString::from("--level"),
            OsString::from("hard"),
        ]
    );
    assert_eq!(env_of(&command.envs, GAME_ID_ENV), Some(GAME_ID));
    assert_eq!(
        env_of(&command.envs, WINE_PREFIX_ENV),
        Some(format!("{dir}/prefix").as_str())
    );
    assert_eq!(
        env_of(&command.envs, PROTON_PATH_ENV),
        Some(proton.display().to_string().as_str())
    );
    assert_eq!(env_of(&command.envs, PROTON_LOG_ENV), None);
    assert_eq!(env_of(&command.envs, MANGOHUD_ENV), None);
    let names = names_of(&command.envs);
    let own = names.iter().position(|name| *name == "OWN_FLAG").unwrap();
    let game_id = names.iter().position(|name| *name == GAME_ID_ENV).unwrap();
    assert!(
        game_id < own,
        "the game's own env comes after the wrapper's"
    );
}

#[test]
fn proton_log_and_mangohud_follow_the_settings() {
    let profile = WrappedGame {
        proton: ProtonChoice::Discover,
    };
    let custom = custom_of(profile.launch_method(&Settings::default()));
    let game = install_of(Box::leak(Box::new(profile)), "umu_toggles");
    let on = custom_command(
        &game,
        &custom,
        &settings_with("easy", true, true),
        Vec::new(),
    );
    assert_eq!(env_of(&on.envs, PROTON_LOG_ENV), Some("1"));
    assert_eq!(env_of(&on.envs, MANGOHUD_ENV), Some("1"));
    let off = custom_command(
        &game,
        &custom,
        &settings_with("easy", false, false),
        Vec::new(),
    );
    assert_eq!(env_of(&off.envs, PROTON_LOG_ENV), None);
    assert_eq!(env_of(&off.envs, MANGOHUD_ENV), None);
}

#[test]
fn the_settings_reach_launch_method() {
    let profile = WrappedGame {
        proton: ProtonChoice::Discover,
    };
    let easy = custom_of(profile.launch_method(&settings_with("easy", false, false)));
    let hard = custom_of(profile.launch_method(&settings_with("hard", false, false)));
    assert_eq!(easy.args, ["--level", "easy"]);
    assert_eq!(hard.args, ["--level", "hard"]);
}

fn context_for(wrapper: LaunchWrapper, roots: Vec<PathBuf>) -> WrapperContext {
    WrapperContext {
        wrapper,
        prefix_dir: Some(PathBuf::from("/prefixes/one")),
        settings: Settings::default(),
        steam_roots: roots,
        home: "/home/u".to_owned(),
        isolation_helper: None,
        loopback_forwards: Vec::new(),
    }
}

fn umu_wrapper(proton: ProtonChoice) -> LaunchWrapper {
    LaunchWrapper::Umu {
        proton,
        game_id: GAME_ID.to_owned(),
    }
}

#[test]
fn windows_ignores_the_wrapper_and_runs_the_program_natively() {
    let context = context_for(umu_wrapper(ProtonChoice::Discover), Vec::new());
    let wrapped = context.wrap_for(true, "C:\\game\\game.exe".to_owned(), vec!["-x".to_owned()]);
    assert_eq!(wrapped.program, "C:\\game\\game.exe");
    assert_eq!(wrapped.args, ["-x"]);
    assert!(wrapped.envs.is_empty());
}

#[test]
fn no_wrapper_leaves_the_command_alone_on_linux() {
    let context = context_for(LaunchWrapper::None, Vec::new());
    let wrapped = context.wrap_for(false, "/opt/game".to_owned(), vec!["-x".to_owned()]);
    assert_eq!(wrapped.program, "/opt/game");
    assert!(wrapped.envs.is_empty());
}

#[test]
fn discovery_picks_the_newest_custom_build_before_the_official_ones() {
    let root = fresh_dir("umu_discovery");
    let older = fake_proton(&root, "compatibilitytools.d/GE-Proton9-5");
    let newer = fake_proton(&root, "compatibilitytools.d/GE-Proton10-1");
    let official = fake_proton(&root, "steamapps/common/Proton 9.0");
    std::fs::create_dir_all(root.join("compatibilitytools.d/no-script")).unwrap();
    std::fs::create_dir_all(root.join("steamapps/common/Other Game")).unwrap();
    let roots = vec![root];
    assert_eq!(
        find_proton_builds(&roots),
        vec![newer.clone(), older, official]
    );
    let context = context_for(umu_wrapper(ProtonChoice::Discover), roots);
    let wrapped = context.wrap_for(false, "/g.exe".to_owned(), Vec::new());
    assert_eq!(
        env_of(&wrapped.envs, PROTON_PATH_ENV),
        Some(newer.display().to_string().as_str())
    );
}

#[test]
fn with_no_proton_found_umu_gets_its_latest_keyword() {
    let context = context_for(umu_wrapper(ProtonChoice::Discover), Vec::new());
    let wrapped = context.wrap_for(false, "/g.exe".to_owned(), Vec::new());
    assert_eq!(
        env_of(&wrapped.envs, PROTON_PATH_ENV),
        Some(UMU_LATEST_PROTON)
    );
}

#[test]
fn a_chosen_proton_path_wins_over_discovery_and_expands_the_home() {
    let root = fresh_dir("umu_chosen");
    fake_proton(&root, "compatibilitytools.d/GE-Proton10-1");
    let context = context_for(
        umu_wrapper(ProtonChoice::Path("~/protons/mine".to_owned())),
        vec![root],
    );
    let wrapped = context.wrap_for(false, "/g.exe".to_owned(), Vec::new());
    assert_eq!(
        env_of(&wrapped.envs, PROTON_PATH_ENV),
        Some("/home/u/protons/mine")
    );
}

#[test]
fn stop_games_finds_the_umu_processes_through_the_prefix() {
    let context = context_for(umu_wrapper(ProtonChoice::Discover), Vec::new());
    let wrapped = context.wrap_for(false, "/g.exe".to_owned(), Vec::new());
    let prefix = env_of(&wrapped.envs, WINE_PREFIX_ENV).unwrap();
    let environ = format!("HOME=/home/u\0{WINE_PREFIX_ENV}={prefix}\0");
    assert!(environ_uses_compat_dir(
        environ.as_bytes(),
        Path::new("/prefixes/one")
    ));
}

#[cfg(unix)]
fn fake_umu_dir(name: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let dir = fresh_dir(name);
    let script = dir.join(UMU_PROGRAM);
    std::fs::write(
        &script,
        "#!/bin/sh\necho \"umu:$GAMEID:$WINEPREFIX:$1:$2\"\n",
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

#[cfg(unix)]
fn run_with_path(dir: &Path, wrapper: CommandWrapper, context: &SetupContext) -> Vec<String> {
    let mut spec = command_spec("wrapped", &[]);
    spec.program = "tool".to_owned();
    spec.args = vec!["arg".to_owned()];
    spec.wrapper = wrapper;
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    spec.env = vec![("PATH".to_owned(), path)];
    let (sender, receiver) = mpsc::channel();
    let result = run_command(
        &spec,
        context,
        &AtomicBool::new(false),
        &Reporter::new(sender, "wrapped"),
    );
    let events: Vec<SetupEvent> = receiver.try_iter().collect();
    let lines = events
        .iter()
        .filter_map(|event| match event {
            SetupEvent::Log {
                level: LogLevel::Info,
                message,
                ..
            } => Some(message.clone()),
            _ => None,
        })
        .collect();
    result.expect("the step runs");
    lines
}

#[cfg(unix)]
#[test]
fn a_run_command_step_that_inherits_goes_through_umu_with_the_same_env() {
    let dir = fresh_dir("umu_inherit");
    let mut context = context_in(&dir);
    context.wrapper = Some(context_for(umu_wrapper(ProtonChoice::Discover), Vec::new()));
    let bin = fake_umu_dir("umu_inherit_bin");
    let lines = run_with_path(&bin, CommandWrapper::Inherit, &context);
    assert_eq!(lines, vec![format!("umu:{GAME_ID}:/prefixes/one:tool:arg")]);
}

#[cfg(unix)]
#[test]
fn a_run_command_step_without_inherit_runs_the_program_itself() {
    let dir = fresh_dir("umu_no_inherit");
    let mut context = context_in(&dir);
    context.wrapper = Some(context_for(umu_wrapper(ProtonChoice::Discover), Vec::new()));
    let bin = fake_umu_dir("umu_no_inherit_bin");
    let tool = bin.join("tool");
    std::fs::write(&tool, "#!/bin/sh\necho \"plain:$1\"\n").unwrap();
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let lines = run_with_path(&bin, CommandWrapper::None, &context);
    assert_eq!(lines, vec!["plain:arg".to_owned()]);
}

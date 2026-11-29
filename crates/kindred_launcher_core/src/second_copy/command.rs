use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::proton::find_proton_files_dir;
use kindred_hook::net::{LINK_ENV_SUFFIX, NAME_ENV_SUFFIX};
use kindred_wire::EnvPrefixes;

use crate::profile::{CustomLaunch, GameProfile, WorkingDir, expand_placeholders};
use crate::second_copy::{
    BLOCK_SAVES_ENV_SUFFIX, BOOT_SLOT_ENV_SUFFIX, NEW_GAME_NAME_ENV_SUFFIX,
    NEW_GAME_SLOT_ENV_SUFFIX, PROTON_SCRIPT_NAME,
};
use crate::settings::Settings;
use crate::steam::GameInstall;
use crate::wine_path::home_text;

const STEAM_APP_ID_ENV: &str = "SteamAppId";
const STEAM_GAME_ID_ENV: &str = "SteamGameId";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyCommand {
    pub program: PathBuf,
    pub args: Vec<OsString>,
    pub envs: Vec<(String, String)>,
    pub current_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProtonSetup {
    pub script: PathBuf,
    pub steam_root: PathBuf,
    pub runtime_entry: Option<PathBuf>,
}

impl CopyCommand {
    pub fn shell_line(&self) -> String {
        let mut parts = vec![
            format!("cd {}", quote(&self.current_dir.to_string_lossy())),
            "&&".to_owned(),
            "env".to_owned(),
        ];
        parts.extend(
            self.envs
                .iter()
                .map(|(key, value)| format!("{key}={}", quote(value))),
        );
        parts.push(quote(&self.program.to_string_lossy()));
        parts.extend(self.args.iter().map(|arg| quote(&arg.to_string_lossy())));
        parts.join(" ")
    }

    pub fn env_names(&self) -> String {
        self.envs
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

pub fn copy_environment(
    prefixes: EnvPrefixes,
    link_port: u16,
    name: &str,
    boot_slot: Option<u8>,
    new_game: Option<(u8, &str)>,
) -> Vec<(String, String)> {
    let mut envs = vec![
        (prefixes.env_name(LINK_ENV_SUFFIX), link_port.to_string()),
        (prefixes.env_name(NAME_ENV_SUFFIX), name.to_owned()),
        (prefixes.env_name(BLOCK_SAVES_ENV_SUFFIX), "1".to_owned()),
    ];
    if let Some(slot) = boot_slot {
        envs.push((prefixes.env_name(BOOT_SLOT_ENV_SUFFIX), slot.to_string()));
    }
    if let Some((slot, game_name)) = new_game {
        envs.push((
            prefixes.env_name(NEW_GAME_SLOT_ENV_SUFFIX),
            slot.to_string(),
        ));
        envs.push((
            prefixes.env_name(NEW_GAME_NAME_ENV_SUFFIX),
            game_name.to_owned(),
        ));
    }
    envs
}

pub fn proton_script_from_config_info(config_info: &str) -> Option<PathBuf> {
    let files_dir = find_proton_files_dir(config_info)?;
    Some(files_dir.parent()?.join(PROTON_SCRIPT_NAME))
}

pub fn copy_command<P: GameProfile + 'static>(
    game: &GameInstall<P>,
    settings: &Settings,
    copy_envs: Vec<(String, String)>,
    proton: Option<&ProtonSetup>,
) -> CopyCommand {
    let exe = game.exe_path();
    let mut envs = copy_envs;
    let Some(proton) = proton else {
        envs.extend(steam_app_envs(game.profile.steam_app_id()));
        return CopyCommand {
            program: exe,
            args: Vec::new(),
            envs,
            current_dir: game.game_dir.clone(),
        };
    };
    let library = &game.steamapps_dir;
    let tool_dir = proton.script.parent().unwrap_or(Path::new("/"));
    let mut tool_paths = tool_dir.display().to_string();
    if let Some(runtime_dir) = proton
        .runtime_entry
        .as_ref()
        .and_then(|entry| entry.parent())
    {
        tool_paths.push(':');
        tool_paths.push_str(&runtime_dir.display().to_string());
    }
    envs.extend([
        (
            "STEAM_COMPAT_DATA_PATH".to_owned(),
            game.proton_compat_dir(settings)
                .unwrap_or_default()
                .display()
                .to_string(),
        ),
        (
            "STEAM_COMPAT_CLIENT_INSTALL_PATH".to_owned(),
            proton.steam_root.display().to_string(),
        ),
        (
            "STEAM_COMPAT_INSTALL_PATH".to_owned(),
            game.game_dir.display().to_string(),
        ),
        (
            "STEAM_COMPAT_LIBRARY_PATHS".to_owned(),
            library.display().to_string(),
        ),
        ("STEAM_COMPAT_TOOL_PATHS".to_owned(), tool_paths),
        (
            "STEAM_COMPAT_APP_ID".to_owned(),
            game.profile.steam_app_id().to_owned(),
        ),
    ]);
    envs.extend(steam_app_envs(game.profile.steam_app_id()));
    match &proton.runtime_entry {
        Some(entry) => CopyCommand {
            program: entry.clone(),
            args: vec![
                OsString::from("--verb=run"),
                OsString::from("--"),
                proton.script.clone().into_os_string(),
                OsString::from("run"),
                exe.into_os_string(),
            ],
            envs,
            current_dir: game.game_dir.clone(),
        },
        None => CopyCommand {
            program: proton.script.clone(),
            args: vec![OsString::from("run"), exe.into_os_string()],
            envs,
            current_dir: game.game_dir.clone(),
        },
    }
}

pub fn steam_game_command<P: GameProfile + 'static>(
    game: &GameInstall<P>,
    args: &[String],
) -> CopyCommand {
    CopyCommand {
        program: game.exe_path(),
        args: args.iter().map(OsString::from).collect(),
        envs: steam_app_envs(game.profile.steam_app_id()),
        current_dir: game.game_dir.clone(),
    }
}

pub fn steam_app_envs(app_id: &str) -> Vec<(String, String)> {
    [STEAM_APP_ID_ENV, STEAM_GAME_ID_ENV]
        .map(|name| (name.to_owned(), app_id.to_owned()))
        .to_vec()
}

pub fn custom_command<P: GameProfile + 'static>(
    game: &GameInstall<P>,
    custom: &CustomLaunch,
    settings: &Settings,
    copy_envs: Vec<(String, String)>,
) -> CopyCommand {
    let exe = game.exe_path().to_string_lossy().into_owned();
    let game_dir = game.game_dir.to_string_lossy().into_owned();
    let home = home_text();
    let expand = |template: &str| expand_placeholders(template, &exe, &game_dir, &home);
    let program = expand(&custom.program);
    let args: Vec<String> = custom.args.iter().map(|arg| expand(arg)).collect();
    let wrapped = game.wrapper_context(custom, settings).wrap(program, args);
    let mut envs = copy_envs;
    envs.extend(wrapped.envs);
    envs.extend(
        custom
            .env
            .iter()
            .map(|(name, value)| (name.clone(), expand(value))),
    );
    let current_dir = match &custom.working_dir {
        WorkingDir::GameDir => game.game_dir.clone(),
        WorkingDir::Path(template) => PathBuf::from(expand(template)),
    };
    CopyCommand {
        program: PathBuf::from(wrapped.program),
        args: wrapped.args.into_iter().map(OsString::from).collect(),
        envs,
        current_dir,
    }
}

fn quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

use std::ffi::OsString;

use crate::profile::{GameProfile, LaunchMethod, LaunchWrapper};
use crate::second_copy::{CopyCommand, build_command};
use crate::self_check::{CheckSection, SHOWN_ENV_VALUE_NAMES};
use crate::settings::Settings;
use crate::steam::GameInstall;

const CHECK_LINK_PORT: u16 = 0;
const CHECK_COPY_NAME: &str = "self-check";

pub fn add_launch_section<P: GameProfile + 'static>(
    section: &mut CheckSection,
    game: &GameInstall<P>,
    settings: &Settings,
) {
    section.line(
        "method",
        method_text(&game.profile.launch_method(settings)),
        true,
    );
    match game.prefix_dir(settings) {
        Some(prefix) => section.line("prefix", prefix.display().to_string(), true),
        None => section.line("prefix", "none", true),
    }
    match build_command(
        game,
        settings,
        CHECK_LINK_PORT,
        CHECK_COPY_NAME,
        None,
        None,
        None,
    ) {
        Ok(command) => add_command_lines(section, &command),
        Err(error) => section.line("command", error, false),
    }
}

fn method_text(method: &LaunchMethod) -> String {
    match method {
        LaunchMethod::SteamProton => "Steam + Proton".to_owned(),
        LaunchMethod::Custom(custom) => match &custom.wrapper {
            LaunchWrapper::None => "custom, native".to_owned(),
            LaunchWrapper::Umu { game_id, .. } => format!("custom, umu (game id {game_id})"),
        },
    }
}

fn add_command_lines(section: &mut CheckSection, command: &CopyCommand) {
    section.line("program", command.program.display().to_string(), true);
    section.line("args", args_text(&command.args), true);
    section.line(
        "working dir",
        command.current_dir.display().to_string(),
        command.current_dir.is_dir(),
    );
    section.line("env", env_text(&command.envs), true);
}

fn args_text(args: &[OsString]) -> String {
    args.iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

fn env_text(envs: &[(String, String)]) -> String {
    envs.iter()
        .map(|(name, value)| {
            if SHOWN_ENV_VALUE_NAMES.contains(&name.as_str()) {
                format!("{name}={value}")
            } else {
                name.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

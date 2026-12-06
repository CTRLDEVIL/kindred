use std::path::PathBuf;

use crate::profile::{LaunchWrapper, ProtonChoice};
use crate::proton::{LoopbackForward, isolated, newest_proton_build};
use crate::settings::{
    ISOLATE_NETWORK_SETTING_ID, MANGOHUD_SETTING_ID, PROTON_LOG_SETTING_ID, PROTON_PATH_SETTING_ID,
    Settings,
};
use crate::wine_path::expand_tilde;

pub const UMU_PROGRAM: &str = "umu-run";
pub const UMU_LATEST_PROTON: &str = "GE-Proton";
pub const GAME_ID_ENV: &str = "GAMEID";
pub const WINE_PREFIX_ENV: &str = "WINEPREFIX";
pub const PROTON_PATH_ENV: &str = "PROTONPATH";
pub const PROTON_LOG_ENV: &str = "PROTON_LOG";
pub const MANGOHUD_ENV: &str = "MANGOHUD";
const ON_VALUE: &str = "1";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WrappedCommand {
    pub program: String,
    pub args: Vec<String>,
    pub envs: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub struct WrapperContext {
    pub wrapper: LaunchWrapper,
    pub prefix_dir: Option<PathBuf>,
    pub settings: Settings,
    pub steam_roots: Vec<PathBuf>,
    pub home: String,
    pub isolation_helper: Option<PathBuf>,
    pub loopback_forwards: Vec<LoopbackForward>,
}

impl WrapperContext {
    pub fn wrap(&self, program: String, args: Vec<String>) -> WrappedCommand {
        self.wrap_for(cfg!(windows), program, args)
    }

    pub fn wrap_for(&self, windows: bool, program: String, args: Vec<String>) -> WrappedCommand {
        let wrapped = self.wrap_without_isolation_for(windows, program, args);
        // Checked after every wrapper shape, so isolation never silently drops for a non-umu
        // profile; where `unshare` does not exist (Windows) the launch fails instead.
        if self.settings.bool(ISOLATE_NETWORK_SETTING_ID) {
            return isolated(
                wrapped,
                self.isolation_helper.as_deref(),
                &self.settings,
                &self.loopback_forwards,
            );
        }
        wrapped
    }

    /// For setup children (installers, tools) that may need the network; only the game is isolated.
    pub fn wrap_without_isolation(&self, program: String, args: Vec<String>) -> WrappedCommand {
        self.wrap_without_isolation_for(cfg!(windows), program, args)
    }

    fn wrap_without_isolation_for(
        &self,
        windows: bool,
        program: String,
        args: Vec<String>,
    ) -> WrappedCommand {
        let LaunchWrapper::Umu { proton, game_id } = &self.wrapper else {
            return plain(program, args);
        };
        if windows {
            return plain(program, args);
        }
        let mut wrapped_args = vec![program];
        wrapped_args.extend(args);
        WrappedCommand {
            program: UMU_PROGRAM.to_owned(),
            args: wrapped_args,
            envs: self.umu_envs(proton, game_id),
        }
    }

    fn umu_envs(&self, proton: &ProtonChoice, game_id: &str) -> Vec<(String, String)> {
        let mut envs = vec![(GAME_ID_ENV.to_owned(), game_id.to_owned())];
        if let Some(prefix) = &self.prefix_dir {
            envs.push((WINE_PREFIX_ENV.to_owned(), prefix.display().to_string()));
        }
        envs.push((PROTON_PATH_ENV.to_owned(), self.proton_path(proton)));
        if self.settings.bool(PROTON_LOG_SETTING_ID) {
            envs.push((PROTON_LOG_ENV.to_owned(), ON_VALUE.to_owned()));
        }
        if self.settings.bool(MANGOHUD_SETTING_ID) {
            envs.push((MANGOHUD_ENV.to_owned(), ON_VALUE.to_owned()));
        }
        envs
    }

    fn proton_path(&self, proton: &ProtonChoice) -> String {
        let chosen = match proton {
            ProtonChoice::Path(text) if !text.is_empty() => {
                Some(PathBuf::from(expand_tilde(text, &self.home)))
            }
            _ => self.settings.path(PROTON_PATH_SETTING_ID),
        };
        chosen
            .or_else(|| newest_proton_build(&self.steam_roots))
            .map_or_else(
                || UMU_LATEST_PROTON.to_owned(),
                |path| path.display().to_string(),
            )
    }
}

fn plain(program: String, args: Vec<String>) -> WrappedCommand {
    WrappedCommand {
        program,
        args,
        envs: Vec::new(),
    }
}

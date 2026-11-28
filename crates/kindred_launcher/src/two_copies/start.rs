use std::path::Path;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{InstallOutcome, Ledger, install_dll};
use kindred_launcher_core::second_copy::{CopyCommand, build_command, start_second_copy_logged};
use kindred_launcher_core::steam::GameInstall;

use crate::launcher::{Launcher, Session, ledger_path};
use crate::saved::logs_dir;
use crate::setup::identity;
use crate::two_copies::guest_plan::GuestPlan;
use crate::two_copies::spec::{CopyRole, TwoCopiesSpec, TwoCopyPorts};
use crate::two_copies::watched_copy::{CopyEnded, WatchedCopy};

const DLL_OVERRIDES_ENV: &str = "WINEDLLOVERRIDES";
const DLL_OVERRIDES_MODE: &str = "n,b";
const HOST_LAUNCHER_LOG_SUFFIX: &str = "host-copy-output.log";
const GUEST_LAUNCHER_LOG_SUFFIX: &str = "guest-copy-output.log";
const LOG_PREFIX: &str = "two copies: ";

impl<S: Session> Launcher<S> {
    pub fn start_two_copies(&mut self) -> bool {
        let Some(spec) = S::two_copies_spec() else {
            return false;
        };
        let Some(game) = self.game.clone().filter(|game| game.exe_present()) else {
            self.note("the game was not found");
            return false;
        };
        if self.any_game_running {
            self.note("close the running game first");
            return false;
        }
        if let Err(error) = self.install_mod_before_start(&game) {
            self.note(&error);
            return false;
        }
        self.stop_two_copies();
        let ports = match S::open_two_copy_links(self) {
            Ok(ports) => ports,
            Err(error) => {
                self.note(&error);
                return false;
            }
        };
        let (host, guest) = match self.copy_commands(&game, &spec, ports) {
            Ok(commands) => commands,
            Err(error) => {
                self.note(&error);
                return false;
            }
        };
        let log_name = launcher_log_name(HOST_LAUNCHER_LOG_SUFFIX);
        match start_second_copy_logged(&host, identity(), &log_name) {
            Ok(copy) => {
                self.note(&format!("host copy started: {}", copy.command_line));
                self.two_copies.copies.push(WatchedCopy::new(copy));
            }
            Err(error) => {
                self.note(&format!("could not start the host copy: {error}"));
                return false;
            }
        }
        self.two_copies.guest = Some(GuestPlan {
            command: guest,
            log_file_name: launcher_log_name(GUEST_LAUNCHER_LOG_SUFFIX),
            delay_seconds: spec.guest_start_delay_seconds,
            host_linked_at: None,
        });
        true
    }

    pub fn step_two_copies(&mut self, now_seconds: f64) {
        for copy in &mut self.two_copies.copies {
            let lines = copy.take_new_lines();
            self.log.extend(lines);
        }
        let host_linked = S::own_game_state(self).linked;
        let Some(plan) = self.two_copies.guest.as_mut() else {
            return;
        };
        if !plan.due(host_linked, now_seconds) {
            return;
        }
        let Some(plan) = self.two_copies.guest.take() else {
            return;
        };
        match start_second_copy_logged(&plan.command, identity(), &plan.log_file_name) {
            Ok(copy) => {
                self.note(&format!("guest copy started: {}", copy.command_line));
                self.two_copies.copies.push(WatchedCopy::new(copy));
            }
            Err(error) => self.note(&format!("could not start the guest copy: {error}")),
        }
    }

    pub fn start_dev_copy(
        &mut self,
        role: CopyRole,
        port: u16,
        name: &str,
        dynamic_args: &[String],
        dynamic_envs: &[(String, String)],
    ) -> Result<(), String> {
        let spec =
            S::two_copies_spec().ok_or_else(|| "this game has no copy settings".to_owned())?;
        let game = self
            .game
            .clone()
            .filter(|game| game.exe_present())
            .ok_or_else(|| "the game was not found".to_owned())?;
        let (label, suffix, args, envs) = match role {
            CopyRole::Host => (
                "host",
                HOST_LAUNCHER_LOG_SUFFIX,
                spec.host_args,
                spec.host_envs,
            ),
            CopyRole::Guest => (
                "guest",
                GUEST_LAUNCHER_LOG_SUFFIX,
                spec.guest_args,
                spec.guest_envs,
            ),
        };
        let mut command = copy_command_for(&game, port, name, label, args, envs, dynamic_args)?;
        command.envs.extend(dynamic_envs.iter().cloned());
        let copy = start_second_copy_logged(&command, identity(), &launcher_log_name(suffix))?;
        self.note(&format!("{label} game started: {}", copy.command_line));
        self.two_copies.copies.push(WatchedCopy::new(copy));
        Ok(())
    }

    pub fn own_copy_ended(&self) -> Option<CopyEnded> {
        self.two_copies.copies.last().and_then(WatchedCopy::ended)
    }

    pub fn own_copy_seconds_running(&self) -> Option<f64> {
        self.two_copies
            .copies
            .last()
            .filter(|copy| copy.exit.is_none())
            .map(WatchedCopy::seconds_running)
    }

    pub fn stop_two_copies_on_exit(&mut self) {
        self.two_copies.guest = None;
        // The second launcher sees its parent go and closes its own game, so it is left running here.
        drop(self.two_copies.second_launcher.take());
        for watched in self.two_copies.copies.drain(..) {
            watched.copy.kill_tree();
        }
    }

    pub fn stop_two_copies(&mut self) {
        self.two_copies.guest = None;
        if let Some(mut child) = self.two_copies.second_launcher.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        for watched in self.two_copies.copies.drain(..) {
            watched.copy.kill_tree();
        }
    }

    fn install_mod_before_start(&mut self, game: &GameInstall<S::Game>) -> Result<(), String> {
        let source = self
            .dll_source
            .clone()
            .ok_or_else(|| "no mod DLL was found next to the launcher to install".to_owned())?;
        let ledger_file =
            ledger_path().ok_or_else(|| "no cache folder on this system".to_owned())?;
        let outcome = install_dll(
            game.profile,
            &game.game_dir,
            &source,
            &Ledger::new(&ledger_file),
        )
        .map_err(|error| format!("could not install the mod before starting: {error}"))?;
        match outcome {
            InstallOutcome::Installed => self.note("installed the mod before starting"),
            InstallOutcome::Updated => self.note("updated the mod before starting"),
            InstallOutcome::AlreadyCurrent => {}
        }
        self.refresh();
        Ok(())
    }

    pub(super) fn note(&mut self, text: &str) {
        self.log.push(format!("{LOG_PREFIX}{text}"));
    }

    fn copy_commands(
        &self,
        game: &GameInstall<S::Game>,
        spec: &TwoCopiesSpec,
        ports: TwoCopyPorts,
    ) -> Result<(CopyCommand, CopyCommand), String> {
        let host = copy_command_for(
            game,
            ports.host,
            spec.host_name,
            "host",
            spec.host_args,
            spec.host_envs,
            &S::two_copy_args(self, CopyRole::Host),
        )?;
        let guest = copy_command_for(
            game,
            ports.guest,
            spec.guest_name,
            "guest",
            spec.guest_args,
            spec.guest_envs,
            &S::two_copy_args(self, CopyRole::Guest),
        )?;
        Ok((host, guest))
    }
}

fn copy_command_for<G: GameProfile + 'static>(
    game: &GameInstall<G>,
    port: u16,
    name: &str,
    role_label: &str,
    extra_args: &[&str],
    extra_envs: &[(&str, &str)],
    dynamic_args: &[String],
) -> Result<CopyCommand, String> {
    let log_name = format!("{}-{role_label}.log", identity().app_dir_name);
    let log_path = logs_dir().map(|dir| wine_log_path(&dir.join(log_name)));
    let mut command = build_command(game, port, name, None, None, log_path.as_deref())
        .map_err(|error| format!("could not build the {name} command: {error}"))?;
    let loader = Path::new(game.profile.loader_dll_name())
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned());
    if let Some(stem) = loader {
        command.envs.push((
            DLL_OVERRIDES_ENV.to_owned(),
            format!("{stem}={DLL_OVERRIDES_MODE}"),
        ));
    }
    command.envs.extend(
        extra_envs
            .iter()
            .map(|(name, value)| ((*name).to_owned(), (*value).to_owned())),
    );
    command
        .args
        .extend(extra_args.iter().map(|arg| (*arg).into()));
    command.args.extend(dynamic_args.iter().map(Into::into));
    Ok(command)
}

fn launcher_log_name(suffix: &str) -> String {
    format!("{}-{suffix}", identity().app_dir_name)
}

fn wine_log_path(path: &Path) -> String {
    if cfg!(unix) {
        format!("Z:{}", path.display())
    } else {
        path.display().to_string()
    }
}

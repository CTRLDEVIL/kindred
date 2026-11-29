use std::path::{Path, PathBuf};

use eframe::egui::{Context, ViewportCommand};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{ModStatus, game_running};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;
use kindred_launcher_core::update::{
    AvailableUpdate, PayloadTarget, ReinstallDecision, UpdateError, WhatsNew, reinstall_decision,
    runs_from_cargo_target_dir, short_commit, untouched_install_line,
};

#[cfg(feature = "dev-channel")]
use kindred_launcher_core::update::Channel;

use crate::launcher::{
    Launcher, RESTART_TAB_ARGUMENT, RESTART_TAB_SETTINGS, RESTART_UPDATED_ARGUMENT, Session,
    run_install,
};
use crate::platform::{
    apply_hook_update, apply_update, build_config, check_for_update, fetch_release,
    install_game_payload, own_build,
};
use crate::saved::{data_dir, setup_work_dir};
use crate::setup::{dev_build, identity};
use crate::tasks::Task;

type CheckResult = Result<Option<AvailableUpdate>, UpdateError>;
type ApplyResult = Result<Vec<String>, UpdateError>;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateState {
    #[default]
    Idle,
    Checking,
    UpToDate,
    Updated(String),
    Available(Box<AvailableUpdate>),
    Updating,
    Failed(String),
}

#[derive(Default)]
pub struct Updater {
    pub state: UpdateState,
    check_task: Option<Task<CheckResult>>,
    apply_task: Option<Task<ApplyResult>>,
    started_at_launch: bool,
    mod_update_requested: bool,
    updating_to: Option<String>,
    pub server_text: Option<String>,
    exe_before_update: Option<PathBuf>,
    bootstrap_task: Option<Task<ApplyResult>>,
    bootstrap_tried_for: Vec<PathBuf>,
    apply_when_found: bool,
    pub whats_new: Option<WhatsNew>,
    whats_new_of_update: Option<WhatsNew>,
}

impl Updater {
    pub fn bootstrapping(&self) -> bool {
        self.bootstrap_task.is_some()
    }

    pub fn load_whats_new(&mut self) {
        self.whats_new = data_dir().and_then(|dir| WhatsNew::load_from(&dir));
    }
}

impl<S: Session> Launcher<S> {
    pub fn update_url(&self) -> Option<String> {
        let build = build_config();
        #[cfg(feature = "dev-channel")]
        let configured = (build.channel == Channel::Dev)
            .then_some(self.config.update_url.as_deref())
            .flatten();
        #[cfg(not(feature = "dev-channel"))]
        let configured: Option<&str> = None;
        configured
            .or(build.update_url.as_deref())
            .map(str::trim)
            .filter(|url| !url.is_empty())
            .map(str::to_owned)
    }

    /// The short build the build server offers for the game known by `game_id`, when it offers one.
    pub fn server_build_for(&self, game_id: &str) -> Option<String> {
        match &self.updater.state {
            UpdateState::Available(update) if update.plan.hook_for(game_id).is_some() => {
                Some(short_commit(&update.manifest.commit).to_owned())
            }
            _ => None,
        }
    }

    pub fn payload_targets(&self) -> Vec<PayloadTarget> {
        let Some(launcher_dir) = std::env::current_exe()
            .ok()
            .and_then(|exe| exe.parent().map(Path::to_path_buf))
        else {
            return Vec::new();
        };
        identity()
            .games
            .iter()
            .filter_map(|profile| {
                let game_dir = self.game_dir_of(profile.game_id());
                let work_dir = setup_work_dir(profile.game_id());
                PayloadTarget::for_profile(
                    *profile,
                    &launcher_dir,
                    game_dir.as_deref(),
                    work_dir.as_deref(),
                )
            })
            .collect()
    }

    fn game_dir_of(&self, game_id: &str) -> Option<PathBuf> {
        self.game
            .iter()
            .chain(self.cards.iter().filter_map(|card| card.install.as_ref()))
            .find(|game| game.profile.game_id() == game_id)
            .map(|game| game.game_dir.clone())
    }

    pub fn start_payload_bootstrap(&mut self, ctx: &Context) {
        if self.updater.bootstrap_task.is_some()
            || matches!(self.updater.state, UpdateState::Updating)
        {
            return;
        }
        let targets = self.payload_targets();
        let untried: Vec<PayloadTarget> = targets
            .into_iter()
            .filter(|target| !self.updater.bootstrap_tried_for.contains(&target.dir))
            .collect();
        if untried.is_empty() {
            return;
        }
        self.updater
            .bootstrap_tried_for
            .extend(untried.iter().map(|target| target.dir.clone()));
        let missing: Vec<PayloadTarget> = untried
            .into_iter()
            .filter(|target| !target.is_complete())
            .collect();
        if missing.is_empty() {
            return;
        }
        let Some(url) = self.update_url() else {
            return;
        };
        self.log.push(format!(
            "downloading the game files for {} from {url}...",
            missing
                .iter()
                .map(|target| target.display_name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ));
        let public_key_hex = build_config().public_key_hex.clone();
        self.updater.bootstrap_task = Some(Task::spawn(
            move || {
                let release = fetch_release(&url, &public_key_hex, std::env::consts::OS)?;
                let mut lines = vec![format!(
                    "the build server offers {}",
                    short_commit(&release.manifest.commit)
                )];
                lines.extend(install_game_payload(&release, &missing)?);
                Ok(lines)
            },
            ctx.clone(),
        ));
    }

    pub fn start_update_check(&mut self, ctx: &Context) {
        let Some(url) = self.update_url() else {
            return;
        };
        if matches!(
            self.updater.state,
            UpdateState::Checking | UpdateState::Updating
        ) {
            return;
        }
        self.updater.state = UpdateState::Checking;
        self.log.push(format!("checking for updates at {url}"));
        let public_key_hex = build_config().public_key_hex.clone();
        self.updater.check_task = Some(Task::spawn(
            move || check_for_update(&url, &public_key_hex, &own_build(), std::env::consts::OS),
            ctx.clone(),
        ));
    }

    pub fn start_mod_update(&mut self, ctx: &Context) {
        if self.update_url().is_none() {
            if !self.any_game_running {
                self.start_install(ctx);
            }
            return;
        }
        if self.any_game_running {
            self.updater.state = UpdateState::Failed("Close the game first".to_owned());
            return;
        }
        self.updater.mod_update_requested = true;
        self.start_update_check(ctx);
    }

    pub fn start_update_apply(&mut self, ctx: &Context, install_mod: bool) {
        let UpdateState::Available(update) = self.updater.state.clone() else {
            return;
        };
        if install_mod && self.any_game_running {
            self.updater.state = UpdateState::Failed("Close the game first".to_owned());
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            self.updater.state = UpdateState::Failed("Launcher file not found".to_owned());
            return;
        };
        let mod_installed = matches!(self.mod_status, ModStatus::Current | ModStatus::Outdated);
        let mut reinstall_into: Vec<GameInstall<S::Game>> = Vec::new();
        if !self.any_game_running && (install_mod || mod_installed) {
            reinstall_into.extend(self.game.clone());
        }
        for card in &self.cards {
            let installed_by_us =
                matches!(card.mod_status, ModStatus::Current | ModStatus::Outdated);
            let already_listed = reinstall_into
                .iter()
                .any(|game| game.profile.game_id() == card.profile.game_id());
            if installed_by_us
                && !already_listed
                && let Some(game) = card.install.clone()
            {
                reinstall_into.push(game);
            }
        }
        self.log.push(format!(
            "updating to {}...",
            short_commit(&update.manifest.commit)
        ));
        let reinstall_into: Vec<(GameInstall<S::Game>, Settings)> = reinstall_into
            .into_iter()
            .map(|game| {
                let settings = self.config.settings_for(game.profile, Some(&game.game_dir));
                (game, settings)
            })
            .collect();
        let payload = self.payload_targets();
        self.updater.whats_new_of_update = Some(WhatsNew::of_update(&update));
        self.updater.state = UpdateState::Updating;
        self.updater.updating_to = Some(short_commit(&update.manifest.commit).to_owned());
        self.updater.exe_before_update = Some(exe.clone());
        self.updater.apply_task = Some(Task::spawn(
            move || {
                let hook_only = takes_hook_only_update(&exe);
                run_update(&update, &exe, &payload, reinstall_into, hook_only)
            },
            ctx.clone(),
        ));
    }

    pub(super) fn tick_updates(&mut self, ctx: &Context) {
        if !self.updater.started_at_launch {
            self.updater.started_at_launch = true;
            if self.dev.update_now && self.update_url().is_some() {
                self.log
                    .push("dev: checking for an update and applying it".to_owned());
                self.updater.apply_when_found = true;
                self.start_update_check(ctx);
            } else if !dev_build() && self.config.check_for_updates && self.update_url().is_some() {
                self.start_update_check(ctx);
            }
        }
        if let Some(result) = self.updater.check_task.as_ref().and_then(Task::try_take) {
            self.updater.check_task = None;
            self.finish_check(result, ctx);
        }
        if let Some(result) = self.updater.apply_task.as_ref().and_then(Task::try_take) {
            self.updater.apply_task = None;
            self.finish_apply(result, ctx);
        }
        if let Some(result) = self
            .updater
            .bootstrap_task
            .as_ref()
            .and_then(Task::try_take)
        {
            self.updater.bootstrap_task = None;
            match result {
                Ok(lines) => self.log.extend(lines),
                Err(error) => self
                    .log
                    .push(format!("could not download the game files: {error}")),
            }
        }
        self.start_payload_bootstrap(ctx);
    }

    fn finish_check(&mut self, result: CheckResult, ctx: &Context) {
        let mod_update_requested = std::mem::take(&mut self.updater.mod_update_requested);
        match result {
            Ok(Some(update)) => {
                self.log.push(format!(
                    "update available: {}",
                    short_commit(&update.manifest.commit)
                ));
                self.updater.state = UpdateState::Available(Box::new(update));
                if mod_update_requested {
                    self.start_update_apply(ctx, true);
                } else if std::mem::take(&mut self.updater.apply_when_found) {
                    self.start_update_apply(ctx, false);
                }
            }
            Ok(None) => {
                self.log.push(format!(
                    "up to date: the build server has nothing newer than {}",
                    short_commit(&own_build().commit)
                ));
                self.updater.state = UpdateState::UpToDate;
                if mod_update_requested {
                    self.start_install(ctx);
                }
            }
            Err(error) => {
                self.log.push(format!("update check failed: {error}"));
                self.updater.state = UpdateState::Failed(error.to_string());
                if mod_update_requested {
                    self.log
                        .push("installing the mod that came with the launcher".to_owned());
                    self.start_install(ctx);
                }
            }
        }
    }

    fn finish_apply(&mut self, result: ApplyResult, ctx: &Context) {
        match result {
            Ok(lines) => {
                self.log.extend(lines);
                let short = self.updater.updating_to.take().unwrap_or_default();
                self.log.push(format!("Mod updated to {short}"));
                self.updater.state = UpdateState::Updated(short.clone());
                if let Some(whats_new) = self.updater.whats_new_of_update.take() {
                    if let Some(dir) = data_dir()
                        && let Err(error) = whats_new.save_in(&dir)
                    {
                        self.log
                            .push(format!("could not keep the list of changes: {error}"));
                    }
                    self.updater.whats_new = Some(whats_new);
                }
                let exe = self.updater.exe_before_update.take();
                if exe.as_deref().is_none_or(takes_hook_only_update) {
                    self.log.push(
                        "a build from a cargo target folder keeps its own launcher".to_owned(),
                    );
                    self.refresh();
                } else {
                    self.log
                        .push(format!("restarting into the new launcher {short}"));
                    restart_launcher(exe, &short, ctx);
                }
            }
            Err(error) => {
                self.log.push(format!("update failed: {error}"));
                self.updater.state = UpdateState::Failed(error.to_string());
            }
        }
    }
}

fn run_update<P: GameProfile + 'static>(
    update: &AvailableUpdate,
    exe: &Path,
    payload: &[PayloadTarget],
    reinstall_into: Vec<(GameInstall<P>, Settings)>,
    hook_only: bool,
) -> ApplyResult {
    let mut lines = if hook_only {
        apply_hook_update(update, exe, payload)?
    } else {
        let mut lines = apply_update(update, exe, payload)?;
        lines.push("downloaded and verified the new launcher".to_owned());
        lines
    };
    for (game, settings) in reinstall_into {
        if game_running(game.profile) {
            lines.push(format!(
                "{} started during the update, the mod was not reinstalled",
                game.profile.display_name()
            ));
            continue;
        }
        if reinstall_decision(&update.plan, game.profile)
            == ReinstallDecision::ManifestHasNoHookForThisGame
        {
            lines.push(untouched_install_line(game.profile));
            continue;
        }
        let dll = exe
            .parent()
            .map(|dir| dir.join(game.profile.hook_dll_name()));
        let report = run_install(game, &settings, dll);
        lines.extend(report.lines);
    }
    Ok(lines)
}

fn takes_hook_only_update(exe: &Path) -> bool {
    dev_build() && runs_from_cargo_target_dir(exe)
}

fn restart_launcher(exe: Option<PathBuf>, updated_to: &str, ctx: &Context) {
    if let Some(exe) = exe {
        let mut kept = Vec::new();
        let mut skip_value = false;
        for argument in std::env::args_os().skip(1) {
            let text = argument.to_string_lossy();
            if skip_value {
                skip_value = false;
            } else if text == RESTART_TAB_ARGUMENT || text == RESTART_UPDATED_ARGUMENT {
                skip_value = true;
            } else {
                kept.push(argument.clone());
            }
        }
        let _ = std::process::Command::new(exe)
            .args(kept)
            .args([RESTART_TAB_ARGUMENT, RESTART_TAB_SETTINGS])
            .args([RESTART_UPDATED_ARGUMENT, updated_to])
            .spawn();
    }
    ctx.send_viewport_cmd(ViewportCommand::Close);
}

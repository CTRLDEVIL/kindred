use std::path::{Path, PathBuf};

use eframe::egui::{Context, ViewportCommand};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{ModStatus, game_running};
use kindred_launcher_core::settings::Settings;
use kindred_launcher_core::steam::GameInstall;
use kindred_launcher_core::update::{
    AvailableUpdate, PayloadTarget, ReinstallDecision, UpdateError, WhatsNew, reinstall_decision,
    runs_from_cargo_target_dir, untouched_install_line,
};

#[cfg(feature = "dev-channel")]
use kindred_launcher_core::update::Channel;

use crate::launcher::payload::PayloadState;
use crate::launcher::{
    FailureLines, Launcher, RESTART_TAB_ARGUMENT, RESTART_TAB_SETTINGS, RESTART_UPDATED_ARGUMENT,
    Session, run_install,
};
use crate::platform::{
    apply_hook_update, apply_update, build_config, check_for_update, own_build, own_build_name,
};
use crate::saved::{data_dir, setup_work_dir};
use crate::setup::identity;
use crate::tasks::Task;

type CheckResult = Result<Option<AvailableUpdate>, UpdateError>;
type ApplyResult = Result<FailureLines, UpdateError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangelogPanel {
    Available { install_mod: bool },
    WhatsNew,
}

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
    pub changelog_panel: Option<ChangelogPanel>,
    check_task: Option<Task<CheckResult>>,
    apply_task: Option<Task<ApplyResult>>,
    started_at_launch: bool,
    mod_update_requested: bool,
    updating_to: Option<String>,
    pub server_text: Option<String>,
    exe_before_update: Option<PathBuf>,
    pub(super) payload: PayloadState,
    apply_when_found: bool,
    pub whats_new: Option<WhatsNew>,
    whats_new_of_update: Option<WhatsNew>,
}

impl Updater {
    pub fn bootstrapping(&self) -> bool {
        self.payload.busy()
    }

    pub fn load_whats_new(&mut self) {
        self.whats_new = data_dir().and_then(|dir| WhatsNew::load_from(&dir));
    }

    pub fn open_update_changelog(&mut self, install_mod: bool) -> bool {
        if matches!(self.state, UpdateState::Available(_)) {
            self.changelog_panel = Some(ChangelogPanel::Available { install_mod });
            true
        } else {
            false
        }
    }

    pub fn open_whats_new_changelog(&mut self) -> bool {
        if self.whats_new.is_some() {
            self.changelog_panel = Some(ChangelogPanel::WhatsNew);
            true
        } else {
            false
        }
    }

    pub fn close_changelog_panel(&mut self) {
        self.changelog_panel = None;
    }

    pub fn changelog_panel_open(&self) -> bool {
        matches!(
            (self.changelog_panel, &self.state, &self.whats_new),
            (
                Some(ChangelogPanel::Available { .. }),
                UpdateState::Available(_),
                _,
            ) | (Some(ChangelogPanel::WhatsNew), _, Some(_))
        )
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
                Some(update.manifest.build_name())
            }
            _ => None,
        }
    }

    pub(super) fn raw_payload_targets(&self) -> Vec<PayloadTarget> {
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

    pub fn open_update_changelog(&mut self, install_mod: bool) -> bool {
        self.updater.open_update_changelog(install_mod)
    }

    pub fn open_whats_new_changelog(&mut self) -> bool {
        self.updater.open_whats_new_changelog()
    }

    pub fn close_changelog_panel(&mut self) {
        self.updater.close_changelog_panel();
    }

    pub fn skip_available_update(&mut self) -> bool {
        let UpdateState::Available(update) = &self.updater.state else {
            return false;
        };
        let commit = update.manifest.commit.clone();
        self.updater.changelog_panel = None;
        self.config.skipped_update_commit = Some(commit);
        S::apply_settings(self);
        true
    }

    pub fn apply_changelog_update(&mut self, ctx: &Context) -> bool {
        let Some(ChangelogPanel::Available { install_mod }) = self.updater.changelog_panel else {
            return false;
        };
        if !matches!(self.updater.state, UpdateState::Available(_)) {
            self.updater.changelog_panel = None;
            return false;
        }
        self.updater.changelog_panel = None;
        self.start_update_apply(ctx, install_mod);
        true
    }

    pub fn start_update_apply(&mut self, ctx: &Context, install_mod: bool) {
        let UpdateState::Available(update) = self.updater.state.clone() else {
            return;
        };
        self.updater.changelog_panel = None;
        if install_mod && self.any_game_running {
            self.updater.state = UpdateState::Failed("Close the game first".to_owned());
            return;
        }
        let Ok(exe) = std::env::current_exe() else {
            self.updater.state = UpdateState::Failed("Launcher file not found".to_owned());
            return;
        };
        if self.config.skipped_update_commit.take().is_some() {
            S::apply_settings(self);
        }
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
        self.log
            .push(format!("updating to {}...", update.manifest.build_name()));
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
        self.updater.updating_to = Some(update.manifest.build_name());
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
            } else if self.config.check_for_updates
                && self.update_url().is_some()
                && !std::env::current_exe().is_ok_and(|exe| runs_from_cargo_target_dir(&exe))
            {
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
        self.tick_payload(ctx);
    }

    pub fn finish_check(
        &mut self,
        result: Result<Option<AvailableUpdate>, UpdateError>,
        ctx: &Context,
    ) {
        let mod_update_requested = std::mem::take(&mut self.updater.mod_update_requested);
        match result {
            Ok(Some(update)) => {
                let already_skipped = self.config.skipped_update_commit.as_deref()
                    == Some(update.manifest.commit.as_str());
                self.log.push(format!(
                    "update available: {}",
                    update.manifest.build_name()
                ));
                self.updater.state = UpdateState::Available(Box::new(update));
                if mod_update_requested {
                    self.start_update_apply(ctx, true);
                } else if std::mem::take(&mut self.updater.apply_when_found) {
                    self.start_update_apply(ctx, false);
                } else if !already_skipped {
                    self.updater.open_update_changelog(false);
                }
            }
            Ok(None) => {
                self.log.push(format!(
                    "up to date: the build server has nothing newer than {}",
                    own_build_name()
                ));
                if matches!(
                    self.updater.changelog_panel,
                    Some(ChangelogPanel::Available { .. })
                ) {
                    self.updater.changelog_panel = None;
                }
                self.updater.state = UpdateState::UpToDate;
                if mod_update_requested {
                    self.start_install(ctx);
                }
            }
            Err(error) => {
                let plain = error.plain("check for a launcher update");
                if matches!(
                    self.updater.changelog_panel,
                    Some(ChangelogPanel::Available { .. })
                ) {
                    self.updater.changelog_panel = None;
                }
                self.updater.state = UpdateState::Failed(plain.player.clone());
                self.failures.record(&mut self.log, plain);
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
                self.failures.record_lines(&mut self.log, lines);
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
                let verified: Vec<PathBuf> = self
                    .payload_targets()
                    .into_iter()
                    .map(|target| target.dir)
                    .collect();
                self.updater.payload.mark_verified(verified);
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
                let plain = error.plain("apply the update");
                self.updater.state = UpdateState::Failed(plain.player.clone());
                self.failures.record(&mut self.log, plain);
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
    let mut lines = FailureLines::default();
    if hook_only {
        lines.lines = apply_hook_update(update, exe, payload)?;
    } else {
        lines.lines = apply_update(update, exe, payload)?;
        lines.line("downloaded and verified the new launcher");
    }
    for (game, settings) in reinstall_into {
        if game_running(game.profile) {
            lines.line(format!(
                "{} started during the update, the mod was not reinstalled",
                game.profile.display_name()
            ));
            continue;
        }
        if reinstall_decision(&update.plan, game.profile)
            == ReinstallDecision::ManifestHasNoHookForThisGame
        {
            lines.line(untouched_install_line(game.profile));
            continue;
        }
        let dll = exe
            .parent()
            .map(|dir| dir.join(game.profile.hook_dll_name()));
        let report = run_install(game, &settings, dll);
        lines.append(report.into_failure_lines());
    }
    Ok(lines)
}

fn takes_hook_only_update(exe: &Path) -> bool {
    runs_from_cargo_target_dir(exe)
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

use std::path::{Path, PathBuf};

use eframe::egui::Context;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{ModStatus, dll_origin};
use kindred_launcher_core::update::{PayloadTarget, UpdateError};

use crate::launcher::{Launcher, Session, UpdateState, run_install};
use crate::platform::{
    add_override, build_config, ensure_game_payload, ensure_missing_hooks, fetch_release,
    own_build,
};
use crate::setup::identity;
use crate::tasks::Task;

pub const PAYLOAD_INSTALLING_NOTE: &str = "Installing the game files…";
const NO_UPDATE_SERVER_NOTE: &str =
    "no update server is set, so the game files cannot be downloaded";
const NO_GAME_FOLDER_NOTE: &str =
    "the game folder is not known yet, so the game files are not installed yet";
const FOREIGN_LOADER_NOTE: &str =
    "is in the game folder and did not come from this launcher, so the game files are left alone";

type PayloadResult = Result<Vec<String>, UpdateError>;

#[derive(Debug, Clone)]
pub struct PayloadFetch {
    pub update_url: String,
    pub public_key_hex: String,
    pub targets: Vec<PayloadTarget>,
    pub launcher_dir: Option<PathBuf>,
}

#[derive(Default)]
pub struct PayloadState {
    task: Option<Task<PayloadResult>>,
    task_dirs: Vec<PathBuf>,
    task_started_for_start: bool,
    attempted_dirs: Vec<PathBuf>,
    verified_dirs: Vec<PathBuf>,
    failure_for_start: Option<String>,
    logged_once: Vec<String>,
    repaint: Option<Context>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapPlan {
    Nothing,
    MissingUpdateServer,
    Attempt(Vec<PayloadTarget>),
}

impl PayloadState {
    pub fn busy(&self) -> bool {
        self.task.is_some()
    }

    pub fn remember_repaint(&mut self, ctx: &Context) {
        if self.repaint.is_none() {
            self.repaint = Some(ctx.clone());
        }
    }

    pub fn mark_verified(&mut self, dirs: impl IntoIterator<Item = PathBuf>) {
        for dir in dirs {
            if !self.verified_dirs.contains(&dir) {
                self.verified_dirs.push(dir);
            }
        }
    }
}

impl<S: Session> Launcher<S> {
    pub fn payload_busy(&self) -> bool {
        self.updater.payload.busy()
    }

    pub fn payload_targets(&self) -> Vec<PayloadTarget> {
        self.payload_targets_and_foreign().0
    }

    pub fn payload_fetch(&self) -> Option<PayloadFetch> {
        let update_url = self.update_url()?;
        let targets = self.payload_targets();
        (!targets.is_empty()).then(|| PayloadFetch {
            update_url,
            public_key_hex: build_config().public_key_hex.clone(),
            targets,
            launcher_dir: current_launcher_dir(),
        })
    }

    fn payload_targets_and_foreign(&self) -> (Vec<PayloadTarget>, Vec<String>) {
        let mut ours = Vec::new();
        let mut foreign = Vec::new();
        for target in self.raw_payload_targets() {
            let loader_is_foreign = identity()
                .games
                .iter()
                .find(|profile| profile.game_id() == target.game_id)
                .is_some_and(|profile| {
                    let loader = profile.loader_dll_name();
                    let path = target.dir.join(loader);
                    target.file_names.iter().any(|name| name == loader)
                        && path.is_file()
                        && !dll_origin(*profile, &path).is_ours()
                });
            if loader_is_foreign {
                foreign.push(target.display_name.clone());
            } else {
                ours.push(target);
            }
        }
        (ours, foreign)
    }

    pub fn log_once(&mut self, key: &str, text: String) {
        if self
            .updater
            .payload
            .logged_once
            .iter()
            .any(|seen| seen == key)
        {
            return;
        }
        self.updater.payload.logged_once.push(key.to_owned());
        self.log.push(text);
    }

    pub fn start_payload_bootstrap(&mut self, ctx: &Context) {
        if self.updater.payload.busy() || matches!(self.updater.state, UpdateState::Updating) {
            return;
        }
        let (targets, foreign) = self.payload_targets_and_foreign();
        for name in foreign {
            self.log_once(
                &format!("foreign:{name}"),
                format!("the loader of {name} {FOREIGN_LOADER_NOTE}"),
            );
        }
        if targets.is_empty() {
            if identity()
                .games
                .iter()
                .any(|profile| profile.game_payload().is_some())
                && self.raw_payload_targets().is_empty()
            {
                self.log_once("no-game-folder", NO_GAME_FOLDER_NOTE.to_owned());
            }
            return;
        }
        let plan = plan_bootstrap(
            targets,
            &self.updater.payload.attempted_dirs,
            self.update_url().is_some(),
        );
        let untried = match plan {
            BootstrapPlan::Nothing => return,
            BootstrapPlan::MissingUpdateServer => {
                self.log_once("no-update-server", NO_UPDATE_SERVER_NOTE.to_owned());
                return;
            }
            BootstrapPlan::Attempt(untried) => untried,
        };
        let Some(fetch) = self.payload_fetch_of(untried) else {
            return;
        };
        self.updater
            .payload
            .attempted_dirs
            .extend(fetch.targets.iter().map(|target| target.dir.clone()));
        self.start_payload_task(ctx, fetch, false);
    }

    fn payload_fetch_of(&self, targets: Vec<PayloadTarget>) -> Option<PayloadFetch> {
        Some(PayloadFetch {
            update_url: self.update_url()?,
            public_key_hex: build_config().public_key_hex.clone(),
            targets,
            launcher_dir: current_launcher_dir(),
        })
    }

    fn start_payload_task(&mut self, ctx: &Context, fetch: PayloadFetch, for_start: bool) {
        self.log.push(format!(
            "checking the game files for {} against {}",
            fetch
                .targets
                .iter()
                .map(|target| target.display_name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            fetch.update_url
        ));
        self.updater.payload.task_dirs = fetch
            .targets
            .iter()
            .map(|target| target.dir.clone())
            .collect();
        self.updater.payload.task_started_for_start = for_start;
        self.updater.payload.task = Some(Task::spawn(
            move || ensure_payload_blocking(&fetch),
            ctx.clone(),
        ));
    }

    pub(super) fn tick_payload(&mut self, ctx: &Context) {
        self.updater.payload.remember_repaint(ctx);
        if let Some(result) = self.updater.payload.task.as_ref().and_then(Task::try_take) {
            self.updater.payload.task = None;
            let for_start = std::mem::take(&mut self.updater.payload.task_started_for_start);
            match result {
                Ok(lines) => {
                    self.log.extend(lines);
                    self.log.push("the game files are in place".to_owned());
                    let dirs = std::mem::take(&mut self.updater.payload.task_dirs);
                    self.updater.payload.mark_verified(dirs);
                    self.refresh();
                }
                Err(error) => {
                    let text = format!("could not install the game files: {error}");
                    self.log.push(text.clone());
                    if for_start {
                        self.updater.payload.failure_for_start = Some(text);
                    }
                }
            }
        }
        self.start_payload_bootstrap(ctx);
    }

    pub fn ensure_payload_for_start(&mut self) -> Result<(), String> {
        let targets = self.payload_targets();
        if targets.is_empty() {
            return Ok(());
        }
        if let Some(failure) = self.updater.payload.failure_for_start.take() {
            return Err(failure);
        }
        if self.updater.payload.busy() {
            return Err(PAYLOAD_INSTALLING_NOTE.to_owned());
        }
        let current = targets.iter().all(|target| {
            self.updater.payload.verified_dirs.contains(&target.dir)
                && target.missing_files().is_empty()
        });
        if current {
            return Ok(());
        }
        let Some(fetch) = self.payload_fetch_of(targets.clone()) else {
            return if targets
                .iter()
                .all(|target| target.missing_files().is_empty())
            {
                Ok(())
            } else {
                Err(NO_UPDATE_SERVER_NOTE.to_owned())
            };
        };
        let Some(ctx) = self.updater.payload.repaint.clone() else {
            return Err(PAYLOAD_INSTALLING_NOTE.to_owned());
        };
        self.start_payload_task(&ctx, fetch, true);
        Err(PAYLOAD_INSTALLING_NOTE.to_owned())
    }

    pub fn prepare_mod_for_start(&mut self) -> Result<(), String> {
        let Some(game) = self.game.clone() else {
            return Err("Game not found".to_owned());
        };
        if self.mod_status == ModStatus::Foreign {
            return Err(format!(
                "A {} this launcher did not install is in the game folder",
                game.profile.loader_dll_name()
            ));
        }
        if game.profile.game_payload().is_some() && self.dll_source.is_none() {
            self.ensure_payload_for_start()?;
            return match add_override(&game, &self.settings) {
                Ok(true) => {
                    self.log.push("added the Proton DLL override".to_owned());
                    Ok(())
                }
                Ok(false) => Ok(()),
                Err(error) => Err(format!("DLL override failed: {error}")),
            };
        }
        if self.mod_status == ModStatus::Current {
            return Ok(());
        }
        let report = run_install(game, &self.settings, self.dll_source.clone());
        let failed = report.failed;
        let last = report.lines.last().cloned();
        self.failures
            .record_lines(&mut self.log, report.into_failure_lines());
        self.refresh();
        if failed {
            return Err(last.unwrap_or_else(|| "Mod install failed".to_owned()));
        }
        Ok(())
    }
}

pub fn plan_bootstrap(
    targets: Vec<PayloadTarget>,
    attempted_dirs: &[PathBuf],
    has_update_server: bool,
) -> BootstrapPlan {
    let untried: Vec<PayloadTarget> = targets
        .into_iter()
        .filter(|target| !attempted_dirs.contains(&target.dir))
        .collect();
    if untried.is_empty() {
        BootstrapPlan::Nothing
    } else if has_update_server {
        BootstrapPlan::Attempt(untried)
    } else {
        BootstrapPlan::MissingUpdateServer
    }
}

fn current_launcher_dir() -> Option<PathBuf> {
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
}

pub fn ensure_payload_blocking(fetch: &PayloadFetch) -> PayloadResult {
    let release = match fetch_release(
        &fetch.update_url,
        &fetch.public_key_hex,
        std::env::consts::OS,
    ) {
        Ok(release) => release,
        Err(error)
            if fetch
                .targets
                .iter()
                .all(|target| target.missing_files().is_empty()) =>
        {
            return Ok(vec![format!(
                "could not reach the build server ({error}); the game files already in place stay as they are"
            )]);
        }
        Err(error) => return Err(error),
    };
    let own = own_build();
    let mut lines = vec![format!(
        "the build server offers {}",
        release.manifest.build_name()
    )];
    lines.extend(ensure_game_payload(&release, &own, &fetch.targets)?);
    if let Some(launcher_dir) = &fetch.launcher_dir {
        lines.extend(ensure_missing_hooks(
            &release,
            &own,
            launcher_dir,
            &fetch.targets,
        )?);
    }
    Ok(lines)
}

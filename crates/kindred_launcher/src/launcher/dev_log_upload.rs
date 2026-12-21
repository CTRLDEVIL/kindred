use std::path::PathBuf;
use std::time::SystemTime;

use eframe::egui::Context;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::log_upload::{
    DEV_LOG_FILE_TAIL_CAP_BYTES, DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME,
    DEV_LOG_SENT_SIGNATURE_FILE_NAME, DEV_LOG_TOTAL_CAP_BYTES, DevLogMeta, collect_dev_log_files,
    detect_os_info, dev_log_upload_enabled, dev_logs_signature, dev_logs_url,
    pack_dev_log_bundle, post_dev_logs,
};
use kindred_launcher_core::logs::{SENT_MARKER_FILE_NAME, SENT_SIGNATURE_FILE_NAME};
use kindred_launcher_core::send_logs::ExtraPath;
use kindred_launcher_core::update::Channel;

use crate::launcher::{Launcher, Session};
use crate::platform::{build_config, own_build_name};
use crate::saved::{cache_dir, logs_dir};
use crate::setup::{dev_build, identity};
use crate::tasks::Task;

const TIMESTAMP_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";
const TRIGGER_STARTUP: &str = "startup_previous";
const TRIGGER_SESSION_EXIT: &str = "session_exit";

enum DevLogOutcome {
    Sent { id: String, kilobytes: usize },
    AlreadySent,
    NothingToSend,
    Failed(String),
}

struct DevLogJob {
    logs_dir: Option<PathBuf>,
    extras: Vec<ExtraPath>,
    url: String,
    user_agent: String,
    token: Option<String>,
    signature_file: PathBuf,
    skip_if_unchanged: bool,
    app: String,
    app_id: String,
    game: String,
    version: String,
    build_commit: String,
    trigger: &'static str,
    install_id: String,
    player_name: String,
    launcher_started_utc: String,
}

pub struct DevLogUploader {
    launcher_started_at: SystemTime,
    startup_checked: bool,
    session_exit_pending: bool,
    task: Option<Task<DevLogOutcome>>,
}

impl DevLogUploader {
    pub fn new(launcher_started_at: SystemTime) -> Self {
        Self {
            launcher_started_at,
            startup_checked: false,
            session_exit_pending: false,
            task: None,
        }
    }

    pub fn mark_session_exit(&mut self) {
        self.session_exit_pending = true;
    }
}

impl<S: Session> Launcher<S> {
    pub fn dev_log_upload_available(&self) -> bool {
        self.config.send_logs
            && dev_log_upload_enabled(
                dev_build(),
                cfg!(feature = "dev-channel"),
                build_config().channel,
                self.update_url().as_deref(),
            )
    }

    pub fn dev_log_upload_busy(&self) -> bool {
        self.dev_log_uploader.task.is_some()
    }

    pub(super) fn tick_dev_log_upload(&mut self, ctx: &Context) {
        if let Some(outcome) = self.dev_log_uploader.task.as_ref().and_then(Task::try_take) {
            self.dev_log_uploader.task = None;
            match outcome {
                DevLogOutcome::Sent { id, kilobytes } => {
                    self.log
                        .push(format!("dev logs sent ({id}, {kilobytes} KB)"));
                }
                DevLogOutcome::AlreadySent | DevLogOutcome::NothingToSend => {}
                DevLogOutcome::Failed(reason) => {
                    self.log.push(format!("dev logs not sent: {reason}"));
                }
            }
        }
        if !self.dev_log_upload_available() || self.dev_log_upload_busy() {
            return;
        }
        let trigger = if !self.dev_log_uploader.startup_checked {
            self.dev_log_uploader.startup_checked = true;
            Some((TRIGGER_STARTUP, true))
        } else if self.dev_log_uploader.session_exit_pending {
            self.dev_log_uploader.session_exit_pending = false;
            Some((TRIGGER_SESSION_EXIT, false))
        } else {
            None
        };
        if let Some((trigger, skip_if_unchanged)) = trigger {
            self.start_dev_log_upload(ctx, trigger, skip_if_unchanged);
        }
    }

    fn start_dev_log_upload(&mut self, ctx: &Context, trigger: &'static str, skip_if_unchanged: bool) {
        let Some(url) = self.update_url().and_then(|update_url| dev_logs_url(&update_url)) else {
            return;
        };
        let dir = logs_dir();
        let Some(sig_dir) = cache_dir().or_else(|| dir.clone()) else {
            return;
        };
        let build = build_config();
        let token = (build.channel == Channel::Dev)
            .then_some(build.log_token.as_deref())
            .flatten()
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned);
        let started: chrono::DateTime<chrono::Utc> = self.dev_log_uploader.launcher_started_at.into();
        let job = DevLogJob {
            logs_dir: dir,
            extras: S::send_logs_extras(self),
            url,
            user_agent: identity().user_agent(),
            token,
            signature_file: sig_dir.join(DEV_LOG_SENT_SIGNATURE_FILE_NAME),
            skip_if_unchanged,
            app: identity().display_name.to_owned(),
            app_id: identity().app_dir_name.to_owned(),
            game: self.profile.game_id().to_owned(),
            version: own_build_name(),
            build_commit: identity().build_commit.to_owned(),
            trigger,
            install_id: self.install_id(),
            player_name: S::player_name(self),
            launcher_started_utc: started.format(TIMESTAMP_FORMAT).to_string(),
        };
        self.dev_log_uploader.task = Some(Task::spawn(move || run_dev_log_upload(&job), ctx.clone()));
    }
}

fn run_dev_log_upload(job: &DevLogJob) -> DevLogOutcome {
    let exclude_names = [
        SENT_MARKER_FILE_NAME,
        SENT_SIGNATURE_FILE_NAME,
        DEV_LOG_SENT_SIGNATURE_FILE_NAME,
    ];
    let (files, skipped) = collect_dev_log_files(
        job.logs_dir.as_deref(),
        &job.extras,
        &exclude_names,
    );
    if files.is_empty() {
        return DevLogOutcome::NothingToSend;
    }
    let signature = dev_logs_signature(&files, &[DEV_LOG_LIVE_LAUNCHER_ARCHIVE_NAME]);
    if job.skip_if_unchanged {
        if signature.is_empty() {
            return DevLogOutcome::NothingToSend;
        }
        let last_sent = std::fs::read_to_string(&job.signature_file).ok();
        if last_sent.as_deref().map(str::trim) == Some(signature.as_str()) {
            return DevLogOutcome::AlreadySent;
        }
    }
    let now = chrono::Utc::now();
    let os_info = detect_os_info();
    let meta = DevLogMeta {
        timestamp_utc: now.format(TIMESTAMP_FORMAT).to_string(),
        timestamp_epoch: now.timestamp().max(0).unsigned_abs(),
        app: job.app.clone(),
        app_id: job.app_id.clone(),
        game: job.game.clone(),
        version: job.version.clone(),
        build_commit: job.build_commit.clone(),
        trigger: job.trigger.to_owned(),
        install_id: job.install_id.clone(),
        player_name: job.player_name.clone(),
        launcher_started_utc: job.launcher_started_utc.clone(),
        os: os_info.summary,
        os_family: os_info.family,
        os_arch: os_info.arch,
        os_version: os_info.version,
        wine_proton: os_info.wine_proton,
        included: Vec::new(),
        skipped: Vec::new(),
    };
    let (zip_bytes, final_meta) = match pack_dev_log_bundle(
        &meta,
        &files,
        &skipped,
        DEV_LOG_FILE_TAIL_CAP_BYTES,
        DEV_LOG_TOTAL_CAP_BYTES,
    ) {
        Ok(packed) => packed,
        Err(error) => return DevLogOutcome::Failed(error.to_string()),
    };
    let id = match post_dev_logs(
        &job.url,
        &job.user_agent,
        job.token.as_deref(),
        &final_meta,
        &zip_bytes,
    ) {
        Ok(id) => id,
        Err(reason) => return DevLogOutcome::Failed(reason),
    };
    if !signature.is_empty() {
        let _ = std::fs::write(&job.signature_file, &signature);
    }
    DevLogOutcome::Sent {
        id,
        kilobytes: zip_bytes.len().div_ceil(1024),
    }
}

use std::path::PathBuf;

use eframe::egui::Context;

use kindred_launcher_core::log_upload::new_install_id;
use kindred_launcher_core::send_logs::{
    PackInputs, SendLogsSpec, pack_send_logs, put_send_logs, send_logs_file_name, send_logs_id,
    send_logs_offered, send_logs_url,
};

use crate::launcher::{Launcher, Session};
use crate::platform::own_build_name;
use crate::saved::{data_dir, logs_dir, main_config_path};
use crate::setup::{LauncherConfig, dev_build, identity};
use crate::tasks::Task;

const STAMP_FORMAT: &str = "%Y%m%d-%H%M%S";
const NOT_FOUND_TEXT: &str = "not found";
const HEADLESS_FAILURE_EXIT_CODE: i32 = 1;
const SENT_NOTE_PREFIX: &str = "Sent \u{b7} ";
const NOT_SENT_NOTE_PREFIX: &str = "Not sent \u{b7} ";

#[derive(Default)]
pub struct SendLogs {
    task: Option<Task<Result<String, String>>>,
    pub note: Option<String>,
}

struct SendLogsJob {
    inputs: PackInputs,
    url: String,
    key: String,
    id: String,
}

impl<S: Session> Launcher<S> {
    pub fn send_logs_shown(&self) -> bool {
        send_logs_offered(dev_build(), S::send_logs_spec().as_ref())
    }

    pub fn send_logs_busy(&self) -> bool {
        self.send_logs.task.is_some()
    }

    pub fn start_send_logs(&mut self, ctx: &Context) {
        if !self.send_logs_shown() || self.send_logs_busy() {
            return;
        }
        let Some(job) = S::send_logs_spec().and_then(|spec| self.send_logs_job(&spec)) else {
            self.send_logs.note = Some(format!("{NOT_SENT_NOTE_PREFIX}no address"));
            return;
        };
        self.send_logs.note = None;
        self.send_logs.task = Some(Task::spawn(move || run_send_logs(&job), ctx.clone()));
    }

    pub(super) fn tick_send_logs(&mut self, ctx: &Context) {
        let Some(outcome) = self.send_logs.task.as_ref().and_then(Task::try_take) else {
            return;
        };
        self.send_logs.task = None;
        match outcome {
            Ok(id) => {
                ctx.copy_text(id.clone());
                self.log.push(format!("logs sent: {id}"));
                self.send_logs.note = Some(format!("{SENT_NOTE_PREFIX}{id}"));
            }
            Err(reason) => {
                self.log.push(format!("logs not sent: {reason}"));
                self.send_logs.note = Some(format!("{NOT_SENT_NOTE_PREFIX}{reason}"));
            }
        }
    }

    fn send_logs_job(&self, spec: &SendLogsSpec) -> Option<SendLogsJob> {
        let key = spec.key_text()?.to_owned();
        let file_name = send_logs_file_name(
            &chrono::Utc::now().format(STAMP_FORMAT).to_string(),
            &S::player_name(self),
            &own_build_name(),
            &new_install_id(),
        );
        let game_folder = self.game.as_ref().map_or_else(
            || NOT_FOUND_TEXT.to_owned(),
            |game| game.game_dir.display().to_string(),
        );
        Some(SendLogsJob {
            url: send_logs_url(spec.url, identity().app_dir_name, &file_name),
            id: send_logs_id(&file_name).to_owned(),
            key,
            inputs: PackInputs {
                logs_dir: logs_dir(),
                config_dir: main_config_path()
                    .as_deref()
                    .and_then(std::path::Path::parent)
                    .map(PathBuf::from),
                data_dir: data_dir(),
                extras: spec
                    .extra_paths
                    .iter()
                    .cloned()
                    .chain(S::send_logs_extras(self))
                    .collect(),
                info: vec![
                    ("app".to_owned(), identity().display_name.to_owned()),
                    ("launcher version".to_owned(), own_build_name()),
                    (
                        "build commit".to_owned(),
                        identity().build_commit.to_owned(),
                    ),
                    ("os".to_owned(), std::env::consts::OS.to_owned()),
                    ("player".to_owned(), S::player_name(self)),
                    ("game folder".to_owned(), game_folder),
                    ("file".to_owned(), file_name),
                ],
            },
        })
    }
}

fn run_send_logs(job: &SendLogsJob) -> Result<String, String> {
    let packed = pack_send_logs(&job.inputs).map_err(|_| "could not pack".to_owned())?;
    put_send_logs(&job.url, &job.key, &packed.zip)?;
    Ok(job.id.clone())
}

pub fn run_send_logs_headless<S: Session>(config: &LauncherConfig<S>) -> i32 {
    config.install();
    let saved = main_config_path()
        .map(|path| crate::saved::SavedConfig::load(&path))
        .unwrap_or_default();
    let mut launcher = Launcher::from_parts(config, saved, None);
    launcher.refresh();
    let Some(job) = S::send_logs_spec().and_then(|spec| launcher.send_logs_job(&spec)) else {
        eprintln!("{NOT_SENT_NOTE_PREFIX}no address");
        return HEADLESS_FAILURE_EXIT_CODE;
    };
    match run_send_logs(&job) {
        Ok(id) => {
            println!("{id}");
            0
        }
        Err(reason) => {
            eprintln!("{NOT_SENT_NOTE_PREFIX}{reason}");
            HEADLESS_FAILURE_EXIT_CODE
        }
    }
}

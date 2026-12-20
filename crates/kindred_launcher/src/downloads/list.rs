use std::path::Path;
use std::time::{Duration, Instant};

use eframe::egui::Context;
use kindred_launcher_core::download::{
    FileState, Manifest, ManifestFile, QueueEvent, fetch_manifest, remove_part,
};
use kindred_launcher_core::plain_error::PlainError;

use crate::downloads::worker::Run;
use crate::game_setup::RateTracker;
use crate::tasks::Task;

const REPAINT_WHILE_RUNNING: Duration = Duration::from_millis(100);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListAction {
    None,
    Reload,
    Start,
    Pause,
    Cancel,
    Retry(usize),
}

#[derive(Debug, Clone)]
pub struct FileRow {
    pub name: String,
    pub size: Option<u64>,
    pub done: u64,
    pub state: FileState,
    pub rate: RateTracker,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Totals {
    pub done: u64,
    pub size: Option<u64>,
    pub files_done: usize,
    pub files: usize,
}

#[derive(Default)]
pub struct DownloadList {
    files: Vec<ManifestFile>,
    rows: Vec<FileRow>,
    total_rate: RateTracker,
    loaded: bool,
    loading: Option<Task<Result<Manifest, PlainError>>>,
    load_error: Option<PlainError>,
    runs: Vec<Run>,
}

impl DownloadList {
    pub fn with_files(files: Vec<ManifestFile>) -> Self {
        let rows = files
            .iter()
            .map(|file| FileRow {
                name: file.path.clone(),
                size: file.size,
                done: 0,
                state: FileState::Waiting,
                rate: RateTracker::default(),
            })
            .collect();
        Self {
            files,
            rows,
            loaded: true,
            ..Self::default()
        }
    }

    pub fn rows(&self) -> &[FileRow] {
        &self.rows
    }

    pub fn load_error(&self) -> Option<&PlainError> {
        self.load_error.as_ref()
    }

    pub fn loading(&self) -> bool {
        self.loading.is_some()
    }

    pub fn is_loaded(&self) -> bool {
        self.loaded
    }

    pub fn running(&self) -> bool {
        !self.runs.is_empty()
    }

    pub fn load(&mut self, url: &'static str, user_agent: String, ctx: &Context) {
        if self.loading() || self.running() {
            return;
        }
        self.load_error = None;
        self.loading = Some(Task::spawn(
            move || fetch_manifest(url, &user_agent),
            ctx.clone(),
        ));
    }

    pub fn startable(&self) -> Vec<usize> {
        self.rows_in(|state| {
            matches!(
                state,
                FileState::Waiting | FileState::Paused | FileState::Cancelled
            )
        })
    }

    pub fn can_resume(&self) -> bool {
        !self.running() && !self.rows_in(|state| *state == FileState::Paused).is_empty()
    }

    pub fn start(
        &mut self,
        rows: Vec<usize>,
        folder: &Path,
        user_agent: &str,
        files_at_once: usize,
    ) {
        if rows.is_empty() {
            return;
        }
        self.runs.push(Run::spawn(
            &self.files,
            rows,
            folder,
            user_agent,
            files_at_once,
        ));
    }

    pub fn pause(&mut self) {
        self.runs.iter().for_each(Run::pause);
        self.show_stopped(FileState::Paused);
    }

    pub fn cancel(&mut self) {
        self.runs.iter().for_each(Run::cancel);
        self.show_stopped(FileState::Cancelled);
    }

    pub fn discard_paused(&mut self, folder: &Path) {
        for index in self.rows_in(|state| *state == FileState::Paused) {
            remove_part(&folder.join(&self.files[index].path));
            self.apply(
                QueueEvent::State {
                    index,
                    state: FileState::Cancelled,
                },
                Instant::now(),
            );
        }
    }

    pub fn totals(&self) -> Totals {
        let sizes: Option<u64> = self.rows.iter().map(|row| row.size).sum();
        Totals {
            done: self.rows.iter().map(|row| row.done).sum(),
            size: sizes,
            files_done: self
                .rows
                .iter()
                .filter(|row| row.state == FileState::Done)
                .count(),
            files: self.rows.len(),
        }
    }

    pub fn total_rate(&self) -> &RateTracker {
        &self.total_rate
    }

    pub fn apply(&mut self, event: QueueEvent, now: Instant) {
        match event {
            QueueEvent::State { index, state } => {
                let row = &mut self.rows[index];
                match state {
                    FileState::Waiting | FileState::Cancelled => row.done = 0,
                    FileState::Done => row.done = row.size.unwrap_or(row.done),
                    _ => {}
                }
                if state != FileState::Downloading {
                    row.rate = RateTracker::default();
                }
                row.state = state;
            }
            QueueEvent::Size { index, size } => self.rows[index].size = Some(size),
            QueueEvent::Bytes { index, done } => {
                let row = &mut self.rows[index];
                row.done = done;
                row.rate.record(now, done);
            }
            QueueEvent::End { .. } => return,
        }
        let done = self.totals().done;
        self.total_rate.record(now, done);
    }

    pub fn poll(&mut self, now: Instant, ctx: &Context) -> Vec<String> {
        let mut lines = Vec::new();
        if let Some(result) = self.loading.as_ref().and_then(Task::try_take) {
            self.loading = None;
            match result {
                Ok(manifest) => *self = Self::with_files(manifest.files),
                Err(error) => {
                    lines.push(error.detail.clone());
                    self.load_error = Some(error);
                }
            }
        }
        for run in std::mem::take(&mut self.runs) {
            let (events, run) = run.poll();
            for event in events {
                if let QueueEvent::State {
                    index,
                    state: FileState::Failed(error),
                } = &event
                {
                    lines.push(format!("{}: {}", self.rows[*index].name, error.detail));
                }
                self.apply(event, now);
            }
            self.runs.extend(run);
        }
        if self.running() || self.loading() {
            ctx.request_repaint_after(REPAINT_WHILE_RUNNING);
        }
        lines
    }

    fn show_stopped(&mut self, stopped: FileState) {
        // A blocked read only ends at the stall timeout, so the rows show the stop at once and
        // the worker's own events confirm it later.
        for run in &self.runs {
            for &index in run.rows() {
                let row = &mut self.rows[index];
                if matches!(
                    row.state,
                    FileState::Waiting | FileState::Downloading | FileState::Checking
                ) {
                    row.state = stopped.clone();
                    row.rate = RateTracker::default();
                    if stopped == FileState::Cancelled {
                        row.done = 0;
                    }
                }
            }
        }
    }

    fn rows_in(&self, wanted: impl Fn(&FileState) -> bool) -> Vec<usize> {
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| wanted(&row.state))
            .map(|(index, _)| index)
            .collect()
    }
}

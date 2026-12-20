use std::path::PathBuf;
use std::time::Instant;

use eframe::egui::Context;

use kindred_launcher_core::GameProfile;

use crate::downloads::ListAction;
use crate::launcher::{Launcher, Screen, Session};
use crate::setup::identity;

impl<S: Session> Launcher<S> {
    pub fn has_downloads(&self) -> bool {
        self.profile.download_manifest_url().is_some()
    }

    pub fn download_folder(&self) -> Option<PathBuf> {
        let game = self.game.as_ref()?;
        Some(self.profile.download_dir(&game.game_dir, &self.settings))
    }

    pub fn open_downloads(&mut self, ctx: &Context) {
        self.screen = Screen::Downloads;
        if !self.downloads.is_loaded() {
            self.load_downloads(ctx);
        }
    }

    pub fn apply_download_action(&mut self, action: ListAction, ctx: &Context) {
        match action {
            ListAction::None => {}
            ListAction::Reload => self.load_downloads(ctx),
            ListAction::Start => self.start_downloads(self.downloads.startable()),
            ListAction::Retry(row) => self.start_downloads(vec![row]),
            ListAction::Pause => self.downloads.pause(),
            ListAction::Cancel => match self.download_folder() {
                Some(folder) if !self.downloads.running() => {
                    self.downloads.discard_paused(&folder);
                }
                _ => self.downloads.cancel(),
            },
        }
    }

    pub fn tick_downloads(&mut self, ctx: &Context) {
        let lines = self.downloads.poll(Instant::now(), ctx);
        self.log.extend(lines);
    }

    fn load_downloads(&mut self, ctx: &Context) {
        if let Some(url) = self.profile.download_manifest_url() {
            self.downloads.load(url, identity().user_agent(), ctx);
        }
    }

    fn start_downloads(&mut self, rows: Vec<usize>) {
        let Some(folder) = self.download_folder() else {
            return;
        };
        self.log.push("downloading...".to_owned());
        self.downloads.start(
            rows,
            &folder,
            &identity().user_agent(),
            self.config.files_at_once(),
        );
    }
}

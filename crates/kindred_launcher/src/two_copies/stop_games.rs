use eframe::egui::Ui;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::proton::stop_prefix_processes;

use crate::launcher::{Launcher, Session};
use crate::parts::{LINE_BUTTON_HEIGHT_PX, LineTone, line_button};

const BUTTON_SIDE_PADDING_PX: f32 = 20.0;
const STOP_GAMES_LABEL: &str = "Stop games";

impl<S: Session> Launcher<S> {
    pub fn games_stoppable(&self) -> bool {
        self.two_copies.games_started
            && (self.any_game_running
                || self.two_copies.second_launcher.is_some()
                || self
                    .two_copies
                    .copies
                    .iter()
                    .any(|watched| watched.exit.is_none()))
    }

    pub fn stop_games(&mut self) {
        self.end_games(false);
    }

    pub fn stop_games_on_exit(&mut self) {
        self.end_games(true);
    }

    fn end_games(&mut self, wait_for_the_end: bool) {
        if !std::mem::take(&mut self.two_copies.games_started) {
            return;
        }
        self.two_copies.guest = None;
        if let Some(mut child) = self.two_copies.second_launcher.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        for watched in self.two_copies.copies.drain(..) {
            watched.copy.end_tree();
        }
        self.note("stopping the games");
        let Some(game) = &self.game else {
            return;
        };
        let Some(compat_dir) = game.prefix_dir(&self.settings) else {
            return;
        };
        let exe_names = game.profile.exe_names();
        if wait_for_the_end {
            stop_prefix_processes(&compat_dir, exe_names);
        } else {
            std::thread::spawn(move || stop_prefix_processes(&compat_dir, exe_names));
        }
    }
}

pub fn draw_stop_games_button<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    if !launcher.games_stoppable() {
        return;
    }
    let button = line_button(
        ui,
        STOP_GAMES_LABEL,
        LineTone::Warm,
        LINE_BUTTON_HEIGHT_PX,
        Some(BUTTON_SIDE_PADDING_PX),
        true,
    );
    if button.clicked() {
        launcher.stop_games();
    }
}

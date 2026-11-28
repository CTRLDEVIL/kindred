use eframe::egui::Ui;

use crate::launcher::{Launcher, Session};
use crate::parts::{LINE_BUTTON_HEIGHT_PX, LineTone, line_button, section_heading};
use crate::setup::dev_build;
use crate::two_copies::draw_stop_games_button;

const SECTION_GAP_PX: f32 = 8.0;
const BUTTON_SIDE_PADDING_PX: f32 = 20.0;
const START_TWO_COPIES_LABEL: &str = "Start two copies";

pub fn two_copies_shown<S: Session>(launcher: &Launcher<S>) -> bool {
    dev_build() && S::two_copies_spec().is_some() && launcher.game.is_some()
}

pub fn draw_two_copies_section<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    forms: &mut S::Forms,
) {
    section_heading(ui, "Development", None);
    ui.add_space(SECTION_GAP_PX);
    let enabled = launcher.game.is_some() && !launcher.any_game_running;
    let button = line_button(
        ui,
        START_TWO_COPIES_LABEL,
        LineTone::Warm,
        LINE_BUTTON_HEIGHT_PX,
        Some(BUTTON_SIDE_PADDING_PX),
        enabled,
    );
    if button.clicked() {
        start_dev_pair(launcher, forms);
    }
    draw_stop_games_button(ui, launcher);
}

pub fn start_dev_pair<S: Session>(launcher: &mut Launcher<S>, forms: &mut S::Forms) {
    if S::second_launcher_pair() {
        launcher.start_pair_with_second_launcher(forms);
    } else if launcher.start_two_copies() {
        S::two_copies_started(launcher, forms);
    }
}

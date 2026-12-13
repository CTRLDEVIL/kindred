use eframe::egui::Ui;

use crate::launcher::{Launcher, Session};
use crate::parts::{StepDirection, section_heading, stepper_line};

const HEADING_TO_OPTIONS_PX: f32 = 8.0;
const FILES_AT_ONCE_LABEL: &str = "Files at once";

pub(super) fn draw_downloads_section<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    section_heading(ui, "Downloads", None);
    ui.add_space(HEADING_TO_OPTIONS_PX);
    let files_at_once = launcher.config.files_at_once();
    let value = files_at_once.to_string();
    match stepper_line(ui, FILES_AT_ONCE_LABEL, &value, true) {
        Some(StepDirection::Back) => launcher.config.set_files_at_once(files_at_once - 1),
        Some(StepDirection::Forward) => launcher.config.set_files_at_once(files_at_once + 1),
        None => return,
    }
    launcher.save_config();
}

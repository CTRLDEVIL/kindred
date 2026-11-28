use eframe::egui::Ui;

use crate::launcher::{Launcher, Session};
use crate::prerequisites::draw_prerequisite_step;

pub(super) fn draw_prerequisites_section<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let action = draw_prerequisite_step(ui, &mut launcher.prerequisites);
    let ctx = ui.ctx().clone();
    launcher.apply_prerequisite_action(action, &ctx);
}

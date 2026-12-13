use eframe::egui::Ui;

use crate::downloads::draw_downloads;
use crate::launcher::{Launcher, Session};
use crate::motion::page_section;

const PAGE_TOP_GAP_PX: f32 = 4.0;

pub(super) fn draw_downloads_page<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    ui.add_space(PAGE_TOP_GAP_PX);
    let action = page_section(ui, 0, |ui| {
        draw_downloads(
            ui,
            &launcher.downloads,
            launcher.download_folder().is_some(),
        )
    });
    let ctx = ui.ctx().clone();
    launcher.apply_download_action(action, &ctx);
}

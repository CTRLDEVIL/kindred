use eframe::egui::{Label, RichText, Ui};

use crate::launcher::{Launcher, Session};
use crate::palette::ink_muted;
use crate::parts::{LINE_BUTTON_HEIGHT_PX, LineTone, line_button, section_heading};
use crate::style::small_font;

const HEADING_TO_BUTTON_PX: f32 = 8.0;
const BUTTON_LEFT_PX: f32 = 12.0;
const BUTTON_TO_NOTE_PX: f32 = 14.0;
const SEND_LABEL: &str = "Send logs";
const SENDING_LABEL: &str = "Sending\u{2026}";

pub(super) fn draw_send_logs_section<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    section_heading(ui, "Logs", None);
    ui.add_space(HEADING_TO_BUTTON_PX);
    let busy = launcher.send_logs_busy();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_TO_NOTE_PX;
        ui.add_space(BUTTON_LEFT_PX);
        let label = if busy { SENDING_LABEL } else { SEND_LABEL };
        if line_button(
            ui,
            label,
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            !busy,
        )
        .clicked()
        {
            launcher.start_send_logs(ui.ctx());
        }
        if let Some(note) = &launcher.send_logs.note {
            ui.add(
                Label::new(RichText::new(note).font(small_font()).color(ink_muted())).truncate(),
            );
        }
    });
}

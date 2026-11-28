use eframe::egui::{Align, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};

use crate::launcher::{Launcher, Session};
use crate::palette::ink;
use crate::parts::{ControlLook, OptionNesting, field_line, option_line};
use crate::style::body_font;

const SERVER_LINE_HEIGHT_PX: f32 = 30.0;
const SERVER_LABEL_LEFT_PX: f32 = 12.0;
const SERVER_FIELD_WIDTH_PX: f32 = 200.0;
const SERVER_HINT: &str = "host:port";

pub(super) fn draw_dev_channel_options<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    has_server: bool,
) {
    draw_server_line(ui, launcher);
    let logs_look = if has_server && launcher.log_upload_available() {
        ControlLook::Editable
    } else {
        ControlLook::Unavailable
    };
    if option_line(
        ui,
        "Send logs after each game",
        &mut launcher.config.send_logs,
        logs_look,
        OptionNesting::LastBranch,
    )
    .changed()
    {
        S::apply_settings(launcher);
    }
}

fn draw_server_line<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), SERVER_LINE_HEIGHT_PX),
        Sense::hover(),
    );
    ui.painter().text(
        pos2(rect.left() + SERVER_LABEL_LEFT_PX, rect.center().y),
        eframe::egui::Align2::LEFT_CENTER,
        "Build server",
        body_font(),
        ink(),
    );
    let default_text = launcher.update_url().unwrap_or_default();
    let mut server_text = launcher.updater.server_text.take().unwrap_or(default_text);
    let field = Rect::from_min_max(
        pos2(rect.right() - SERVER_FIELD_WIDTH_PX, rect.top()),
        rect.max,
    );
    let changed = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(field)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                field_line(
                    ui,
                    &mut server_text,
                    SERVER_FIELD_WIDTH_PX,
                    SERVER_HINT,
                    body_font(),
                )
                .changed()
            },
        )
        .inner;
    if changed {
        let trimmed = server_text.trim().to_owned();
        launcher.config.update_url = (!trimmed.is_empty()).then_some(trimmed);
        S::apply_settings(launcher);
    }
    launcher.updater.server_text = Some(server_text);
}

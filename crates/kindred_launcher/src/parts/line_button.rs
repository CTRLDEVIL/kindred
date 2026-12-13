use eframe::egui::{Response, Role, Sense, Ui, WidgetInfo, vec2};
use kindred_ui_style::LINE_BUTTON_SIDE_PADDING_PX;

use crate::palette::{hover_wash, ink, ink_muted, ink_unavailable, not_ready};
use crate::parts::{
    caps_galley, paint_button_border, paint_button_ground, paint_unavailable_ground,
};
use crate::theme::controls;

pub use kindred_ui_style::LINE_BUTTON_HEIGHT_PX;

/// How a line button is coloured: plain sand, or warm for an update or a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineTone {
    Plain,
    Warm,
}

/// An outlined button with a spaced-capital label. A disabled one is hatched and greyed.
pub fn line_button(
    ui: &mut Ui,
    label: &str,
    tone: LineTone,
    height: f32,
    side_padding: Option<f32>,
    enabled: bool,
) -> Response {
    let style = controls();
    let padding = side_padding.unwrap_or(LINE_BUTTON_SIDE_PADDING_PX) * style.padding_scale;
    let height = height * style.row_height_scale;
    let galley = caps_galley(ui.painter(), label, ink());
    let size = vec2(galley.size().x + 2.0 * padding, height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let painter = ui.painter();
    let (rest_border, ink) = match (enabled, tone) {
        (false, _) => (ink_unavailable(), ink_unavailable()),
        (true, LineTone::Plain) => (ink_muted(), ink()),
        (true, LineTone::Warm) => (not_ready(), not_ready()),
    };
    let border = if !enabled {
        paint_unavailable_ground(painter, rect);
        rest_border
    } else if response.hovered() {
        if style.filled_buttons {
            paint_button_ground(painter, rect, true);
        } else {
            painter.rect_filled(rect, 0.0, hover_wash());
        }
        ink
    } else {
        paint_button_ground(painter, rect, false);
        rest_border
    };
    paint_button_border(painter, rect, border);
    painter.galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

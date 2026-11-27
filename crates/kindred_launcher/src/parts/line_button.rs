use eframe::egui::{Response, Sense, Stroke, StrokeKind, Ui, vec2};
use kindred_ui_style::LINE_BUTTON_SIDE_PADDING_PX;

use crate::palette::{hatch_line, hover_wash, ink, ink_muted, ink_unavailable, not_ready};
use crate::parts::{caps_galley, paint_hatching};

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
    let padding = side_padding.unwrap_or(LINE_BUTTON_SIDE_PADDING_PX);
    let galley = caps_galley(ui.painter(), label, ink());
    let size = vec2(galley.size().x + 2.0 * padding, height);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let painter = ui.painter();
    let (rest_border, ink) = match (enabled, tone) {
        (false, _) => (ink_unavailable(), ink_unavailable()),
        (true, LineTone::Plain) => (ink_muted(), ink()),
        (true, LineTone::Warm) => (not_ready(), not_ready()),
    };
    let border = if !enabled {
        paint_hatching(painter, rect, hatch_line());
        rest_border
    } else if response.hovered() {
        painter.rect_filled(rect, 0.0, hover_wash());
        ink
    } else {
        rest_border
    };
    painter.rect_stroke(rect, 0.0, Stroke::new(1.0, border), StrokeKind::Inside);
    painter.galley_with_override_text_color(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

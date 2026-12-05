use eframe::egui::{Align2, FontId, Rect, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::lobby::look_paint::{spaced_galley, strong_font};
use crate::palette::{hairline, ink, ink_muted, ink_unavailable};
use crate::parts::{ControlLook, OptionNesting};
use crate::style::body_font;

const ROW_HEIGHT_PX: f32 = 29.0;
const NESTED_LEFT_PX: f32 = 16.0;
const VALUE_SIZE_PX: f32 = 11.0;
const VALUE_SPACING_EM: f32 = 0.14;
const LABEL_SIZE_PX: f32 = 15.0;
const ON_WORD: &str = "ON";
const OFF_WORD: &str = "OFF";

pub fn block_option_row(
    ui: &mut Ui,
    label: &str,
    on: &mut bool,
    look: ControlLook,
    nesting: OptionNesting,
) -> Response {
    let sense = if look.editable() {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut response) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT_PX), sense);
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let painter = ui.painter();
    painter.hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, hairline()),
    );
    let read_only = look != ControlLook::Editable;
    let label_ink = if look == ControlLook::Unavailable || read_only {
        ink_unavailable()
    } else {
        ink_muted()
    };
    let indent = if nesting == OptionNesting::Top {
        0.0
    } else {
        NESTED_LEFT_PX
    };
    painter.text(
        pos2(rect.left() + indent, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(LABEL_SIZE_PX, body_font().family),
        label_ink,
    );
    let (word, value_ink) = match (*on, read_only) {
        (true, false) => (ON_WORD, ink()),
        (true, true) => (ON_WORD, ink_muted()),
        (false, _) => (OFF_WORD, ink_unavailable()),
    };
    let galley = spaced_galley(
        painter,
        word,
        strong_font(VALUE_SIZE_PX),
        value_ink,
        VALUE_SPACING_EM,
    );
    let at = Align2::RIGHT_CENTER.anchor_size(pos2(rect.right(), rect.center().y), galley.size());
    painter.galley(at.min, galley, value_ink);
    if !*on {
        let strike = Rect::from_min_max(
            pos2(at.left(), at.center().y),
            pos2(at.right() - VALUE_SIZE_PX * VALUE_SPACING_EM, at.center().y),
        );
        painter.hline(
            strike.x_range(),
            strike.top(),
            Stroke::new(1.0, ink_unavailable()),
        );
    }
    response
}

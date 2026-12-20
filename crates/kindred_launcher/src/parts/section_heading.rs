use eframe::egui::{Align2, FontId, Role, Sense, Ui, WidgetInfo, pos2, vec2};
use kindred_ui_style::{
    HEADING_ROW_HEIGHT_PX, HEADING_SQUARE_SIDE_PX, HEADING_SQUARE_TO_TEXT_PX,
    HEADING_TO_RULE_GAP_PX,
};

use crate::palette::{ink, ink_muted};
use crate::parts::{double_rule, paint_label_mark};
use crate::style::{CAPS_LETTER_SPACING_EM, caps_font, medium_family, title_family_or};
use crate::theme::controls;

use super::spaced_caps::{caps_galley, label_job};

/// A section's heading: a small solid square, the title in spaced medium capitals, an optional muted note at the
/// right, then the doubled rule.
pub fn section_heading(ui: &mut Ui, title: &str, right_note: Option<&str>) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        draw_heading(ui, title, right_note);
    });
}

fn draw_heading(ui: &mut Ui, title: &str, right_note: Option<&str>) {
    let (rect, response) = ui.allocate_exact_size(
        vec2(ui.available_width(), HEADING_ROW_HEIGHT_PX),
        Sense::hover(),
    );
    response.widget_info(|| WidgetInfo::labeled(Role::Label, true, title));
    let painter = ui.painter();
    let middle = rect.center().y;
    paint_label_mark(
        painter,
        pos2(rect.left() + HEADING_SQUARE_SIDE_PX / 2.0, middle),
        HEADING_SQUARE_SIDE_PX,
        ink(),
    );
    let font = caps_font();
    let title_font = FontId::new(font.size, title_family_or(medium_family()));
    let title = painter.layout_job(label_job(title, title_font, ink(), CAPS_LETTER_SPACING_EM));
    let text_left = if controls().has_mark() {
        rect.left() + HEADING_SQUARE_SIDE_PX + HEADING_SQUARE_TO_TEXT_PX
    } else {
        rect.left()
    };
    painter.galley(pos2(text_left, middle - title.size().y / 2.0), title, ink());
    if let Some(note) = right_note {
        let galley = caps_galley(painter, note, ink_muted());
        let at = Align2::RIGHT_CENTER
            .anchor_size(pos2(rect.right(), middle), galley.size())
            .min;
        painter.galley(at, galley, ink_muted());
    }
    ui.add_space(HEADING_TO_RULE_GAP_PX);
    double_rule(ui);
}

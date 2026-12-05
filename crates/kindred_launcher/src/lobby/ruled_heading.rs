use eframe::egui::{Align2, FontId, Pos2, Rect, Sense, Ui, pos2, vec2};
use kindred_ui_style::LobbyHeadingStyle;

use crate::lobby::look_paint::{display_font, lobby_style, spaced_galley};
use crate::palette::{ink, ink_muted, ink_unavailable};
use crate::parts::section_heading;

const RULED_ROW_HEIGHT_PX: f32 = 36.0;
const RULED_COUNT_ROW_HEIGHT_PX: f32 = 38.0;
const RULED_TITLE_MIDDLE_PX: f32 = 18.0;
const RULED_COUNT_MIDDLE_PX: f32 = 19.0;
const RULED_TITLE_SIZE_PX: f32 = 24.0;
const RULED_TITLE_SPACING_EM: f32 = 0.1;
const RULED_RULE_PX: f32 = 2.0;
const RULED_COUNT_SIZE_PX: f32 = 26.0;
const RULED_COUNT_SPACING_EM: f32 = 0.06;
const RULED_COUNT_SLASH_MARGIN_PX: f32 = 5.0;
const RULED_NOTE_SIZE_PX: f32 = 11.0;
const RULED_NOTE_SPACING_EM: f32 = 0.2;
const COUNT_SEPARATOR: &str = " / ";

pub fn lobby_heading(ui: &mut Ui, title: &str, right_note: Option<&str>) {
    if lobby_style().headings == LobbyHeadingStyle::MarkedDoubleRule {
        section_heading(ui, title, right_note);
        return;
    }
    let row_height = if right_note.is_some_and(|note| note.contains(COUNT_SEPARATOR)) {
        RULED_COUNT_ROW_HEIGHT_PX
    } else {
        RULED_ROW_HEIGHT_PX
    };
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), row_height + RULED_RULE_PX),
        Sense::hover(),
    );
    let painter = ui.painter();
    let middle = rect.top() + RULED_TITLE_MIDDLE_PX;
    let galley = spaced_galley(
        painter,
        &title.to_uppercase(),
        display_font(RULED_TITLE_SIZE_PX),
        ink(),
        RULED_TITLE_SPACING_EM,
    );
    painter.galley(
        pos2(rect.left(), middle - galley.size().y / 2.0),
        galley,
        ink(),
    );
    if let Some(note) = right_note {
        paint_note(
            ui,
            pos2(rect.right(), rect.top() + RULED_COUNT_MIDDLE_PX),
            note,
        );
    }
    painter.rect_filled(
        Rect::from_min_size(
            pos2(rect.left(), rect.bottom() - RULED_RULE_PX),
            vec2(rect.width(), RULED_RULE_PX),
        ),
        0.0,
        ink(),
    );
}

fn paint_note(ui: &Ui, right_middle: Pos2, note: &str) {
    let painter = ui.painter();
    let Some((first, second)) = note.split_once(COUNT_SEPARATOR) else {
        let galley = spaced_galley(
            painter,
            &note.to_uppercase(),
            FontId::proportional(RULED_NOTE_SIZE_PX),
            ink_unavailable(),
            RULED_NOTE_SPACING_EM,
        );
        let at = Align2::RIGHT_CENTER.anchor_size(right_middle, galley.size());
        painter.galley(at.min, galley, ink_unavailable());
        return;
    };
    let font = display_font(RULED_COUNT_SIZE_PX);
    let parts = [(second, ink()), ("/", ink_muted()), (first, ink())];
    let mut right = right_middle.x;
    for (index, (text, colour)) in parts.into_iter().enumerate() {
        let galley = spaced_galley(painter, text, font.clone(), colour, RULED_COUNT_SPACING_EM);
        let at = Align2::RIGHT_CENTER.anchor_size(pos2(right, right_middle.y), galley.size());
        painter.galley(at.min, galley, colour);
        right = at.left()
            - if index == 2 {
                0.0
            } else {
                RULED_COUNT_SLASH_MARGIN_PX
            };
    }
}

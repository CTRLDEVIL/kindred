use eframe::egui::text::LayoutJob;
use eframe::egui::{
    Align2, FontId, Rect, Response, Sense, Stroke, StrokeKind, TextFormat, Ui, pos2, vec2,
};

use crate::lobby::look_paint::{card_fill, display_font, spaced_galley};
use crate::palette::{
    hairline, hard_shadow, ink_muted, ink_muted_on_sand, ink_on_sand, ink_unavailable, sand,
};
use crate::style::body_font;

pub const FRAMED_SAVE_SHADOW_PX: f32 = 5.0;
pub const FRAMED_SAVE_ROW_GAP_PX: f32 = 8.0;
const NUMBER_TILE_WIDTH_PX: f32 = 42.0;
const NUMBER_SIZE_PX: f32 = 28.0;
const BORDER_PX: f32 = 1.5;
const BODY_PAD_TOP_PX: f32 = 8.0;
const BODY_PAD_LEFT_PX: f32 = 12.0;
const BODY_PAD_RIGHT_PX: f32 = 10.0;
const LABEL_SIZE_PX: f32 = 15.5;
const LABEL_MAX_ROWS: usize = 2;
const DETAIL_SIZE_PX: f32 = 11.0;
const DETAIL_SPACING_EM: f32 = 0.16;
const LABEL_TO_DETAIL_PX: f32 = 3.0;
const MIN_ROW_HEIGHT_PX: f32 = 52.0;

pub fn framed_save_row(
    ui: &mut Ui,
    number: usize,
    label: &str,
    detail: &str,
    selected: bool,
) -> Response {
    let width = ui.available_width() - if selected { FRAMED_SAVE_SHADOW_PX } else { 0.0 };
    let label_width = width - NUMBER_TILE_WIDTH_PX - BODY_PAD_LEFT_PX - BODY_PAD_RIGHT_PX;
    let label_ink = if selected { ink_on_sand() } else { ink_muted() };
    let font = FontId::new(LABEL_SIZE_PX, body_font().family);
    let mut job = LayoutJob::single_section(
        label.to_owned(),
        TextFormat {
            font_id: font,
            color: label_ink,
            ..TextFormat::default()
        },
    );
    job.wrap.max_width = label_width;
    job.wrap.max_rows = LABEL_MAX_ROWS;
    job.wrap.overflow_character = Some('\u{2026}');
    let label_galley = ui.painter().layout_job(job);
    let detail_ink = if selected {
        ink_muted_on_sand()
    } else {
        ink_unavailable()
    };
    let detail_galley = spaced_galley(
        ui.painter(),
        &detail.to_uppercase(),
        FontId::proportional(DETAIL_SIZE_PX),
        detail_ink,
        DETAIL_SPACING_EM,
    );
    let height = (BODY_PAD_TOP_PX * 2.0
        + label_galley.size().y
        + LABEL_TO_DETAIL_PX
        + detail_galley.size().y)
        .max(MIN_ROW_HEIGHT_PX);
    let (outer, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    let rect = Rect::from_min_size(outer.min, vec2(width, height));
    let painter = ui.painter();
    let rule = if selected { ink_on_sand() } else { hairline() };
    if selected {
        painter.rect_filled(
            rect.translate(vec2(FRAMED_SAVE_SHADOW_PX, FRAMED_SAVE_SHADOW_PX)),
            0.0,
            hard_shadow(),
        );
        painter.rect_filled(rect, 0.0, sand());
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(BORDER_PX, sand()),
            StrokeKind::Inside,
        );
    } else {
        painter.rect_filled(rect, 0.0, card_fill());
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(BORDER_PX, hairline()),
            StrokeKind::Inside,
        );
    }
    let number_ink = if selected {
        ink_on_sand()
    } else {
        ink_unavailable()
    };
    painter.text(
        pos2(rect.left() + NUMBER_TILE_WIDTH_PX / 2.0, rect.center().y),
        Align2::CENTER_CENTER,
        number,
        display_font(NUMBER_SIZE_PX),
        number_ink,
    );
    painter.vline(
        rect.left() + NUMBER_TILE_WIDTH_PX - BORDER_PX / 2.0,
        rect.y_range(),
        Stroke::new(BORDER_PX, rule),
    );
    let text_left = rect.left() + NUMBER_TILE_WIDTH_PX + BODY_PAD_LEFT_PX;
    let label_height = label_galley.size().y;
    painter.galley(
        pos2(text_left, rect.top() + BODY_PAD_TOP_PX),
        label_galley,
        label_ink,
    );
    painter.galley(
        pos2(
            text_left,
            rect.top() + BODY_PAD_TOP_PX + label_height + LABEL_TO_DETAIL_PX,
        ),
        detail_galley,
        detail_ink,
    );
    response
}

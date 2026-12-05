use eframe::egui::{
    Align2, Color32, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};
use kindred_launcher_core::copy_feedback::{COPIED_HOLD_SECONDS, copied_shown};

use crate::lobby::look_paint::{accent, card_fill, display_font, spaced_galley, strong_font};
use crate::motion::with_clock;
use crate::palette::{hard_shadow, ink, ink_muted, ink_on_sand, ink_unavailable, sand};
use crate::parts::{copy_line_id, spaced_job};
use crate::style::body_font;

pub const TICKET_BOX_HEIGHT_PX: f32 = 40.0;
pub const TICKET_KEY_TO_BOX_PX: f32 = 16.0;
const TICKET_BORDER_PX: f32 = 1.5;
const TICKET_TEXT_LEFT_PX: f32 = 14.0;
const TICKET_TEXT_SIZE_PX: f32 = 15.0;
const TICKET_TEXT_SPACING_EM: f32 = 0.08;
const COPY_BLOCK_PAD_PX: f32 = 14.0;
const COPY_LABEL_SIZE_PX: f32 = 12.0;
const COPY_LABEL_SPACING_EM: f32 = 0.2;
const COPY_ICON_PX: f32 = 9.0;
const COPY_ICON_GAP_PX: f32 = 8.0;
const COPY_LABEL: &str = "COPY";
const COPIED_LABEL: &str = "COPIED";
const GHOST_BORDER_PX: f32 = 2.0;
const GHOST_LABEL_SIZE_PX: f32 = 12.0;
const GHOST_LABEL_SPACING_EM: f32 = 0.2;
const ACCENT_LABEL_SIZE_PX: f32 = 24.0;
const ACCENT_LABEL_SPACING_EM: f32 = 0.3;
const ACCENT_SHADOW_PX: f32 = 5.0;
const KEY_SIZE_PX: f32 = 11.0;
const KEY_SPACING_EM: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockButtonKind {
    Ghost,
    Accent,
}

pub fn ticket_key_width(ui: &Ui, key: &str) -> f32 {
    spaced_galley(
        ui.painter(),
        &key.to_uppercase(),
        FontId::proportional(KEY_SIZE_PX),
        ink_muted(),
        KEY_SPACING_EM,
    )
    .size()
    .x
}

pub fn paint_ticket_key(ui: &Ui, left_middle: Pos2, key: &str) {
    let galley = spaced_galley(
        ui.painter(),
        &key.to_uppercase(),
        FontId::proportional(KEY_SIZE_PX),
        ink_muted(),
        KEY_SPACING_EM,
    );
    let at = Align2::LEFT_CENTER.anchor_size(left_middle, galley.size());
    ui.painter().galley(at.min, galley, ink_muted());
}

pub fn ticket_box(ui: &mut Ui, id_salt: &str, rect: Rect, ticket: &str) -> Response {
    let id = copy_line_id(id_salt);
    let now = ui.input(|input| input.time);
    let copied_at: Option<f64> = ui.data(|data| data.get_temp(id));
    let shown = copied_at.is_some_and(|at| copied_shown((now - at) as f32));
    let label = if shown { COPIED_LABEL } else { COPY_LABEL };
    let galley = spaced_galley(
        ui.painter(),
        label,
        strong_font(COPY_LABEL_SIZE_PX),
        ink_on_sand(),
        COPY_LABEL_SPACING_EM,
    );
    let block_width = 2.0 * COPY_BLOCK_PAD_PX + COPY_ICON_PX + COPY_ICON_GAP_PX + galley.size().x;
    let response = ui.interact(rect, id.with("hit"), Sense::click());
    if response.clicked() {
        ui.ctx().copy_text(ticket.to_owned());
        ui.data_mut(|data| data.insert_temp(id, now));
    }
    if shown && let Some(at) = copied_at {
        let hold_left = COPIED_HOLD_SECONDS - (now - at) as f32;
        with_clock(ui, |clock, _| clock.wake_in(hold_left));
    }
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, card_fill());
    let border = if response.hovered() {
        ink_muted()
    } else {
        ink_unavailable()
    };
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(TICKET_BORDER_PX, border),
        StrokeKind::Inside,
    );
    let block = Rect::from_min_max(
        pos2(rect.right() - block_width, rect.top()),
        rect.right_bottom(),
    );
    painter.rect_filled(block.shrink(TICKET_BORDER_PX), 0.0, sand());
    let text_width = block.left() - rect.left() - TICKET_TEXT_LEFT_PX;
    let mut job = spaced_job(
        ticket,
        FontId::new(TICKET_TEXT_SIZE_PX, body_font().family),
        ink(),
        TICKET_TEXT_SPACING_EM,
    );
    job.wrap.max_width = text_width;
    job.wrap.max_rows = 1;
    job.wrap.overflow_character = Some('\u{2026}');
    let text = painter.layout_job(job);
    painter.galley(
        pos2(
            rect.left() + TICKET_TEXT_LEFT_PX,
            rect.center().y - text.size().y / 2.0,
        ),
        text,
        ink(),
    );
    let icon_left = block.left() + COPY_BLOCK_PAD_PX;
    let middle = rect.center().y;
    painter.add(Shape::convex_polygon(
        vec![
            pos2(icon_left, middle - COPY_ICON_PX / 2.0),
            pos2(icon_left + COPY_ICON_PX * 0.7, middle),
            pos2(icon_left, middle + COPY_ICON_PX / 2.0),
        ],
        Color32::TRANSPARENT,
        Stroke::new(1.2, ink_on_sand()),
    ));
    painter.galley(
        pos2(
            icon_left + COPY_ICON_PX + COPY_ICON_GAP_PX,
            middle - galley.size().y / 2.0,
        ),
        galley,
        ink_on_sand(),
    );
    response
}

pub fn block_button(
    ui: &mut Ui,
    label: &str,
    size: (f32, f32),
    kind: BlockButtonKind,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(size.0, size.1), sense);
    let painter = ui.painter();
    match kind {
        BlockButtonKind::Ghost => {
            let colour = if !enabled {
                ink_unavailable()
            } else if response.hovered() {
                sand()
            } else {
                ink()
            };
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(GHOST_BORDER_PX, colour),
                StrokeKind::Inside,
            );
            let galley = spaced_galley(
                painter,
                &label.to_uppercase(),
                strong_font(GHOST_LABEL_SIZE_PX),
                colour,
                GHOST_LABEL_SPACING_EM,
            );
            painter.galley(rect.center() - galley.size() / 2.0, galley, colour);
        }
        BlockButtonKind::Accent => {
            let (fill, text) = if enabled {
                (accent(), ink())
            } else {
                (hard_shadow(), ink_unavailable())
            };
            painter.rect_filled(
                rect.translate(vec2(ACCENT_SHADOW_PX, ACCENT_SHADOW_PX)),
                0.0,
                hard_shadow(),
            );
            painter.rect_filled(rect, 0.0, fill);
            let galley = spaced_galley(
                painter,
                &label.to_uppercase(),
                display_font(ACCENT_LABEL_SIZE_PX),
                text,
                ACCENT_LABEL_SPACING_EM,
            );
            painter.galley(rect.center() - galley.size() / 2.0, galley, text);
        }
    }
    response
}

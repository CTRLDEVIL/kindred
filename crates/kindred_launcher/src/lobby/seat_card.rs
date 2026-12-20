use eframe::egui::epaint::RectShape;
use eframe::egui::{
    Align2, Color32, Painter, Rect, Stroke, StrokeKind, TextureHandle, Ui, pos2, vec2,
};
use kindred_launcher_core::banner_art::{SeatArt, crop_share_around_focus, fade_alpha};

use crate::lobby::GlyphStrokes;

use crate::lobby::framed_seat::draw_framed_seat;
use crate::lobby::look_paint::lobby_style;
use crate::lobby::seat_ledger::{SeatLedger, draw_seat_ledger, ledger_height};
use crate::palette::{band, hairline, ink, ink_muted, ink_unavailable};
use crate::parts::{FadeAxis, StepDirection, caps_galley, paint_fade_cover, paint_label_mark};
use crate::style::{body_font, light_family};
use crate::theme::controls;

const SEAT_FADE_STOPS: usize = 64;
const SEAT_FADE_START_SHARE: f32 = 0.35;
const SEAT_FADE_START_ALPHA: f32 = 0.10;
const SEAT_INSET_PX: f32 = 14.0;
const SEAT_OVERLAY_FROM_ART_BOTTOM_PX: f32 = 78.0;
const SEAT_NAME_TOP_PX: f32 = 24.0;
const SEAT_NAME_SIZE_PX: f32 = 30.0;
const SEAT_META_GAP_PX: f32 = 14.0;
const SEAT_ART_TO_LEDGER_PX: f32 = 8.0;
const YOU_MARK_SIDE_PX: f32 = 7.0;
const YOU_MARK_TO_TEXT_PX: f32 = 9.0;
const YOU_LABEL: &str = "You";

pub struct SeatCard<'a> {
    pub number: usize,
    pub role: &'a str,
    pub you: bool,
    pub name: &'a str,
    pub name_open: bool,
    pub glyph: Option<GlyphStrokes>,
    pub ledger: SeatLedger<'a>,
}

pub fn draw_seat_card(
    ui: &mut Ui,
    rect: Rect,
    card: &SeatCard,
    art: Option<&TextureHandle>,
    crop: SeatArt,
) -> Option<StepDirection> {
    if let Some(frame) = &lobby_style().card_frame {
        return draw_framed_seat(ui, rect, card, art, crop, frame);
    }
    let art_height =
        (rect.height() - SEAT_ART_TO_LEDGER_PX - ledger_height(card.ledger.has_character)).max(0.0);
    let art_rect = Rect::from_min_size(rect.min, vec2(rect.width(), art_height));
    paint_art(ui, art_rect, art, crop, 1.0);
    paint_texts(ui, art_rect, card);
    let border = Stroke::new(controls().border_width_px, hairline());
    ui.painter().rect_stroke(
        art_rect,
        controls().corner_radius_px,
        border,
        StrokeKind::Inside,
    );
    let ledger_rect = Rect::from_min_max(
        pos2(rect.left(), art_rect.bottom() + SEAT_ART_TO_LEDGER_PX),
        rect.right_bottom(),
    );
    draw_seat_ledger(ui, ledger_rect, &card.ledger)
}

pub fn paint_art_picture(
    painter: &Painter,
    rect: Rect,
    art: Option<&TextureHandle>,
    crop: SeatArt,
    strength: f32,
) {
    painter.rect_filled(rect, 0.0, band());
    if let Some(art) = art {
        let size = art.size_vec2();
        let shown = crop_share_around_focus(
            (size.x, size.y),
            (rect.width(), rect.height()),
            crop.focus,
            crop.height_share,
        );
        let (left_u, right_u) = if crop.mirrored {
            (shown.max_u, shown.min_u)
        } else {
            (shown.min_u, shown.max_u)
        };
        let uv = Rect::from_min_max(pos2(left_u, shown.min_v), pos2(right_u, shown.max_v));
        let tint = Color32::WHITE.gamma_multiply(strength);
        painter.add(RectShape::filled(rect, 0.0, tint).with_texture(art.id(), uv));
    }
}

fn paint_art(ui: &Ui, rect: Rect, art: Option<&TextureHandle>, crop: SeatArt, strength: f32) {
    let painter = ui.painter();
    paint_art_picture(painter, rect, art, crop, strength);
    let last = SEAT_FADE_STOPS - 1;
    let stops: Vec<(f32, f32)> = (0..=last)
        .map(|index| {
            let at = index as f32 / last as f32;
            let into_fade =
                ((at - SEAT_FADE_START_SHARE) / (1.0 - SEAT_FADE_START_SHARE)).clamp(0.0, 1.0);
            let ramp = 1.0 - fade_alpha(into_fade);
            let alpha = SEAT_FADE_START_ALPHA + (1.0 - SEAT_FADE_START_ALPHA) * ramp;
            (rect.top() + at * rect.height(), alpha)
        })
        .collect();
    paint_fade_cover(painter, rect, FadeAxis::Vertical, &stops);
}

fn paint_texts(ui: &Ui, art: Rect, card: &SeatCard) {
    let painter = ui.painter();
    let left = art.left() + SEAT_INSET_PX;
    let right = art.right() - SEAT_INSET_PX;
    let top = art.bottom() - SEAT_OVERLAY_FROM_ART_BOTTOM_PX;
    let number = caps_galley(painter, &format!("{:02}", card.number), ink_muted());
    let middle = top + number.size().y / 2.0;
    let role_left = left + number.size().x + SEAT_META_GAP_PX;
    painter.galley(pos2(left, top), number, ink_muted());
    let role = caps_galley(painter, card.role, ink_muted());
    painter.galley(pos2(role_left, top), role, ink_muted());
    if card.you {
        let you = caps_galley(painter, YOU_LABEL, ink());
        let you_left = right - you.size().x;
        painter.galley(pos2(you_left, top), you, ink());
        paint_label_mark(
            painter,
            pos2(
                you_left - YOU_MARK_TO_TEXT_PX - YOU_MARK_SIDE_PX / 2.0,
                middle,
            ),
            YOU_MARK_SIDE_PX,
            ink(),
        );
    }
    let name_color = if card.name_open {
        ink_unavailable()
    } else {
        ink()
    };
    let mut font = body_font();
    font.size = SEAT_NAME_SIZE_PX;
    font.family = light_family();
    painter.with_clip_rect(art).text(
        pos2(left, top + SEAT_NAME_TOP_PX),
        Align2::LEFT_TOP,
        card.name,
        font,
        name_color,
    );
}

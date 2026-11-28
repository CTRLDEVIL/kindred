use eframe::egui::epaint::RectShape;
use eframe::egui::{Painter, Rect, TextureHandle, pos2};
use kindred_launcher_core::banner_art::{ArtFocus, crop_around_focus, fade_alpha};

use crate::palette::{from_shared, ground};
use crate::parts::{FadeAxis, paint_fade_cover};
use crate::theme::theme;

const FADE_SOLID_PX: f32 = 96.0;
const FADE_EASE_START: f32 = 0.35;
const FOCUS_CLEAR_FROM_PX: f32 = 280.0;
const FADE_FLOOR_ALPHA: f32 = 0.22;
const POINTED_FADE_FLOOR_ALPHA: f32 = 0.06;
const POINTED_RAMP_LIFT: f32 = 0.2;
const FADE_VERTEX_COLUMNS: usize = 129;
const FOCUS_SHARE_OF_CLEAR_PART: f32 = 0.6;
const FOCUS_ANCHOR_Y: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowArtLight {
    pub shown: f32,
    pub brightened: f32,
}

pub fn paint_row_art(
    painter: &Painter,
    art_rect: Rect,
    art: &TextureHandle,
    focus: ArtFocus,
    light: RowArtLight,
) {
    if art_rect.width() <= FADE_SOLID_PX {
        return;
    }
    let clear_left = FOCUS_CLEAR_FROM_PX.min(art_rect.width());
    let focus_x = clear_left + (art_rect.width() - clear_left).max(0.0) * FOCUS_SHARE_OF_CLEAR_PART;
    let anchor = ((focus_x / art_rect.width()).min(1.0), FOCUS_ANCHOR_Y);
    let image_size = art.size_vec2();
    let crop = crop_around_focus(
        (image_size.x, image_size.y),
        (art_rect.width(), art_rect.height()),
        focus,
        anchor,
    );
    let uv = Rect::from_min_max(pos2(crop.min_u, crop.min_v), pos2(crop.max_u, crop.max_v));
    let tint = from_shared(theme().art_tint).gamma_multiply(light.shown);
    painter.add(RectShape::filled(art_rect, 0.0, tint).with_texture(art.id(), uv));
    paint_cover(painter, art_rect, light.brightened);
}

fn paint_cover(painter: &Painter, art_rect: Rect, brightened: f32) {
    let floor = FADE_FLOOR_ALPHA + (POINTED_FADE_FLOOR_ALPHA - FADE_FLOOR_ALPHA) * brightened;
    let ramp_width = art_rect.width() - FADE_SOLID_PX;
    let solid = Rect::from_min_max(
        art_rect.min,
        pos2(art_rect.left() + FADE_SOLID_PX, art_rect.bottom()),
    );
    painter.add(RectShape::filled(solid, 0.0, ground()));
    let last = FADE_VERTEX_COLUMNS - 1;
    let stops: Vec<(f32, f32)> = (0..=last)
        .map(|index| {
            let at = index as f32 / last as f32;
            // The ramp starts part way into the eased curve, so the cover begins to thin at once.
            let eased = fade_alpha(FADE_EASE_START + (1.0 - FADE_EASE_START) * at)
                / fade_alpha(FADE_EASE_START);
            let x = art_rect.left() + FADE_SOLID_PX + at * ramp_width;
            // Under the pointer the cover thins further the farther it is from the text.
            let lift = 1.0 - POINTED_RAMP_LIFT * brightened * at;
            (x, floor + (1.0 - floor) * eased * lift)
        })
        .collect();
    let ramp = Rect::from_min_max(pos2(solid.right(), art_rect.top()), art_rect.max);
    paint_fade_cover(painter, ramp, FadeAxis::Horizontal, &stops);
}

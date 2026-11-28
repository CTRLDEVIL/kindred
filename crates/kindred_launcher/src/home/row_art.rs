use eframe::egui::epaint::RectShape;
use eframe::egui::{Painter, Rect, TextureHandle, pos2, vec2};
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
const BOTTOM_DARKEN_FROM_SHARE: f32 = 0.55;
const BOTTOM_DARKEN_MAX_ALPHA: f32 = 0.5;
const TOP_FADE_PX: f32 = 40.0;
const WINDOW_EDGE_BLEED_MAX_PX: f32 = 80.0;
const EDGE_FADE_STOPS: usize = 96;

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
    let window = painter.ctx().content_rect();
    let art_rect = bleed_to_window_edges(art_rect, window);
    let mut window_painter = painter.clone();
    window_painter.set_clip_rect(window);
    let painter = &window_painter;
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
    paint_edge_fades(painter, art_rect);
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

fn bleed_to_window_edges(art_rect: Rect, window: Rect) -> Rect {
    let reaches = |gap: f32| (0.0..=WINDOW_EDGE_BLEED_MAX_PX).contains(&gap);
    let mut bled = art_rect;
    if reaches(window.right() - art_rect.right()) {
        bled.max.x = window.right();
    }
    if reaches(window.bottom() - art_rect.bottom()) {
        bled.max.y = window.bottom();
    }
    bled
}

fn paint_edge_fades(painter: &Painter, art_rect: Rect) {
    let darken_top = art_rect.top() + art_rect.height() * BOTTOM_DARKEN_FROM_SHARE;
    let bottom = Rect::from_min_max(pos2(art_rect.left(), darken_top), art_rect.max);
    paint_fade_cover(
        painter,
        bottom,
        FadeAxis::Vertical,
        &fade_stops_between(
            bottom.top(),
            bottom.bottom(),
            false,
            BOTTOM_DARKEN_MAX_ALPHA,
        ),
    );
    let top_height = TOP_FADE_PX.min(art_rect.height());
    let top = Rect::from_min_size(art_rect.min, vec2(art_rect.width(), top_height));
    paint_fade_cover(
        painter,
        top,
        FadeAxis::Vertical,
        &fade_stops_between(top.top(), top.bottom(), true, 1.0),
    );
}

fn fade_stops_between(from: f32, to: f32, starts_covered: bool, strongest: f32) -> Vec<(f32, f32)> {
    let last = EDGE_FADE_STOPS - 1;
    (0..=last)
        .map(|index| {
            let at = index as f32 / last as f32;
            let covered_share = if starts_covered {
                fade_alpha(at)
            } else {
                1.0 - fade_alpha(at)
            };
            (from + at * (to - from), covered_share * strongest)
        })
        .collect()
}

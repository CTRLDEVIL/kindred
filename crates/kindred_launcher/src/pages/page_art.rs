use eframe::egui::epaint::RectShape;
use eframe::egui::{Painter, Rect, TextureHandle, pos2};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::banner_art::{ArtFocus, crop_around_focus, fade_alpha};

use crate::home::BannerArtState;
use crate::launcher::{Launcher, Screen, Session};
use crate::palette::from_shared;
use crate::parts::{FadeAxis, paint_fade_cover};
use crate::theme::theme;

const PAGE_ART_BOTTOM_COVER_ALPHA: f32 = 0.85;
const PAGE_ART_TOP_FADE_SHARE: f32 = 0.3;
const PAGE_ART_TOP_COVER_ALPHA: f32 = 0.4;
const PAGE_ART_FADE_STOPS: usize = 96;
const PAGE_ART_FOCUS_ANCHOR: (f32, f32) = (0.5, 0.5);

pub fn paint_page_art<S: Session>(
    painter: &Painter,
    ground_rect: Rect,
    launcher: &mut Launcher<S>,
) {
    if launcher.screen != Screen::Game {
        return;
    }
    let game_id = launcher.profile.game_id();
    let focus = launcher.profile.banner().focus;
    let store = if launcher.game_setup.needs_setup() {
        &mut launcher.setup_page_art
    } else {
        &mut launcher.game_page_art
    };
    if let BannerArtState::Ready(art) = store.state(painter.ctx(), game_id) {
        let band = ground_rect;
        paint_band(painter, band, &art.colour, focus);
    }
}

fn paint_band(painter: &Painter, band: Rect, art: &TextureHandle, focus: ArtFocus) {
    let image_size = art.size_vec2();
    let crop = crop_around_focus(
        (image_size.x, image_size.y),
        (band.width(), band.height()),
        focus,
        PAGE_ART_FOCUS_ANCHOR,
    );
    let uv = Rect::from_min_max(pos2(crop.min_u, crop.min_v), pos2(crop.max_u, crop.max_v));
    painter.add(
        RectShape::filled(band, 0.0, from_shared(theme().art_tint)).with_texture(art.id(), uv),
    );
    let last = PAGE_ART_FADE_STOPS - 1;
    let stops: Vec<(f32, f32)> = (0..=last)
        .map(|index| {
            let at = index as f32 / last as f32;
            let lower = PAGE_ART_TOP_COVER_ALPHA
                + (PAGE_ART_BOTTOM_COVER_ALPHA - PAGE_ART_TOP_COVER_ALPHA) * at * at;
            let top_cover = fade_alpha(at / PAGE_ART_TOP_FADE_SHARE);
            let alpha = 1.0 - (1.0 - top_cover) * (1.0 - lower);
            (band.top() + at * band.height(), alpha)
        })
        .collect();
    paint_fade_cover(painter, band, FadeAxis::Vertical, &stops);
}

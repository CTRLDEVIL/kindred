use eframe::egui::{Rect, pos2};

use crate::lobby::look_paint::lobby_style;
use crate::theme::controls;

pub const LOBBY_BAR_HEIGHT_PX: f32 = 84.0;
const MENU_WIDTH_SHARE: f32 = 0.27;
const MENU_MIN_WIDTH_PX: f32 = 240.0;
const MENU_TO_MAIN_GAP_PX: f32 = 24.0;
const COLUMNS_TOP_NUDGE_PX: f32 = 4.0;
const COLUMNS_TO_BAR_GAP_PX: f32 = 46.0;

pub struct LobbyLayout {
    pub menu: Rect,
    pub main: Rect,
    pub bar: Rect,
}

pub fn lobby_bar_height() -> f32 {
    lobby_style()
        .metrics
        .map_or(LOBBY_BAR_HEIGHT_PX, |metrics| metrics.bar_height_px)
}

pub fn lobby_layout(page: Rect, window: Rect) -> LobbyLayout {
    let scale = controls().padding_scale;
    let bar = Rect::from_min_max(
        pos2(window.left(), window.bottom() - lobby_bar_height()),
        window.right_bottom(),
    );
    let metrics = lobby_style().metrics;
    let top = page.top() + metrics.map_or(COLUMNS_TOP_NUDGE_PX, |metrics| metrics.columns_top_px);
    let to_bar = metrics.map_or(COLUMNS_TO_BAR_GAP_PX * scale, |metrics| {
        metrics.columns_to_bar_gap_px
    });
    let bottom = (bar.top() - to_bar).max(top);
    let narrow = metrics.is_some_and(|metrics| metrics.is_narrow(window.width()));
    let menu_width = metrics.map_or(
        (page.width() * MENU_WIDTH_SHARE).max(MENU_MIN_WIDTH_PX),
        |metrics| {
            if narrow {
                metrics.narrow.menu_width_px
            } else {
                metrics.menu_width_px
            }
        },
    );
    let columns_gap = metrics.map_or(MENU_TO_MAIN_GAP_PX * scale, |metrics| {
        if narrow {
            metrics.narrow.columns_gap_px
        } else {
            metrics.columns_gap_px
        }
    });
    let menu_right = page.left() + menu_width;
    LobbyLayout {
        menu: Rect::from_min_max(pos2(page.left(), top), pos2(menu_right, bottom)),
        main: Rect::from_min_max(
            pos2(menu_right + columns_gap, top),
            pos2(page.right(), bottom),
        ),
        bar,
    }
}

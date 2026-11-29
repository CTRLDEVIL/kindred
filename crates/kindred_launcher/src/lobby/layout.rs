use eframe::egui::{Rect, pos2};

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

pub fn lobby_layout(page: Rect, window: Rect) -> LobbyLayout {
    let scale = controls().padding_scale;
    let bar = Rect::from_min_max(
        pos2(window.left(), window.bottom() - LOBBY_BAR_HEIGHT_PX),
        window.right_bottom(),
    );
    let top = page.top() + COLUMNS_TOP_NUDGE_PX;
    let bottom = (bar.top() - COLUMNS_TO_BAR_GAP_PX * scale).max(top);
    let menu_right = page.left() + (page.width() * MENU_WIDTH_SHARE).max(MENU_MIN_WIDTH_PX);
    LobbyLayout {
        menu: Rect::from_min_max(pos2(page.left(), top), pos2(menu_right, bottom)),
        main: Rect::from_min_max(
            pos2(menu_right + MENU_TO_MAIN_GAP_PX * scale, top),
            pos2(page.right(), bottom),
        ),
        bar,
    }
}

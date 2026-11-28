use imgui::Ui;

use crate::menu_view::ink;
use crate::menu_view::menu_sizes::MENU_WINDOW_SHADOW_OFFSET_PX;
use crate::menu_view::menu_theme::{menu_controls, menu_palette};

/// The hard offset shadow of the current window, drawn behind every window along its right and bottom edges.
pub fn paint_window_shadow(ui: &Ui) {
    if !menu_controls().shows_shadow() {
        return;
    }
    let at = ui.window_pos();
    let size = ui.window_size();
    let right = at[0] + size[0];
    let bottom = at[1] + size[1];
    let offset = MENU_WINDOW_SHADOW_OFFSET_PX;
    let draw = ui.get_background_draw_list();
    let color = ink(menu_palette().hard_shadow);
    draw.add_rect(
        [right, at[1] + offset],
        [right + offset, bottom + offset],
        color,
    )
    .filled(true)
    .build();
    draw.add_rect([at[0] + offset, bottom], [right, bottom + offset], color)
        .filled(true)
        .build();
}

use imgui::DrawListMut;

use kindred_ui_style::LabelMark;

use crate::menu_view::ink;
use crate::menu_view::menu_theme::menu_controls;

/// A solid square of side `side` centred on `center`, the launcher's bullet and "on" mark.
pub fn paint_square(draw: &DrawListMut<'_>, center: [f32; 2], side: f32, color: [u8; 4]) {
    let half = side / 2.0;
    draw.add_rect(
        [center[0] - half, center[1] - half],
        [center[0] + half, center[1] + half],
        ink(color),
    )
    .filled(true)
    .build();
}

/// The same square drawn as a 1 px outline, the "off" mark.
pub fn paint_open_square(draw: &DrawListMut<'_>, center: [f32; 2], side: f32, color: [u8; 4]) {
    let half = side / 2.0;
    draw.add_rect(
        [center[0] - half + 0.5, center[1] - half + 0.5],
        [center[0] + half - 0.5, center[1] + half - 0.5],
        ink(color),
    )
    .build();
}

pub fn paint_label_mark(draw: &DrawListMut<'_>, center: [f32; 2], side: f32, color: [u8; 4]) {
    match menu_controls().label_mark {
        LabelMark::None => {}
        LabelMark::Square => paint_square(draw, center, side, color),
        LabelMark::Diamond => {
            let reach = side * 0.75;
            let top = [center[0], center[1] - reach];
            let right = [center[0] + reach, center[1]];
            let bottom = [center[0], center[1] + reach];
            let left = [center[0] - reach, center[1]];
            draw.add_triangle(top, right, bottom, ink(color))
                .filled(true)
                .build();
            draw.add_triangle(top, bottom, left, ink(color))
                .filled(true)
                .build();
        }
    }
}

use imgui::Ui;

use crate::menu_view::ink;
use crate::menu_view::menu_sizes::{
    MENU_HARD_SHADOW_OFFSET_PX, MENU_LINE_HEIGHT_PX, MENU_ROW_POINTER_SQUARE_CENTRE_X_PX,
    MENU_ROW_POINTER_SQUARE_SIDE_PX, MENU_ROW_TEXT_LEFT_PX, MENU_ROW_TEXT_RIGHT_PADDING_PX,
};
use crate::menu_view::menu_theme::{menu_controls, menu_palette};
use crate::menu_view::parts::{paint_label_mark, paint_unavailable_ground};

const UNMARKED_TEXT_LEFT_PX: f32 = 8.0;

/// One line of a list. The row under the pointer, and the `selected` one, is a sand bar with dark ink, a
/// small square and a hard offset shadow; an unavailable row is hatched and greyed and cannot be picked.
/// `value` is a muted word at the right. Returns true when it was clicked.
pub fn menu_row(
    ui: &Ui,
    label: &str,
    value: Option<&str>,
    selected: bool,
    available: bool,
) -> bool {
    let at = ui.cursor_screen_pos();
    let width = ui.content_region_avail()[0];
    let style = menu_controls();
    let line_height = (MENU_LINE_HEIGHT_PX * style.row_height_scale).round();
    let text_left = if style.has_mark() {
        MENU_ROW_TEXT_LEFT_PX
    } else {
        UNMARKED_TEXT_LEFT_PX
    };
    let size = [width, line_height];
    let clicked = ui.invisible_button(format!("##row-{label}"), size) && available;
    let inverted = available && (selected || ui.is_item_hovered());
    let max = [at[0] + width, at[1] + line_height];
    let middle = at[1] + line_height / 2.0;
    let draw = ui.get_window_draw_list();
    if inverted {
        if style.shows_shadow() {
            let offset = MENU_HARD_SHADOW_OFFSET_PX;
            draw.add_rect(
                [at[0] + offset, at[1] + offset],
                [max[0] + offset, max[1] + offset],
                ink(menu_palette().hard_shadow),
            )
            .filled(true)
            .build();
        }
        draw.add_rect(at, max, ink(menu_palette().sand))
            .filled(true)
            .build();
        paint_label_mark(
            &draw,
            [at[0] + MENU_ROW_POINTER_SQUARE_CENTRE_X_PX, middle],
            MENU_ROW_POINTER_SQUARE_SIDE_PX,
            menu_palette().ink_on_sand,
        );
    } else if !available {
        paint_unavailable_ground(&draw, at, max, menu_palette().hatch_line);
    }
    let (label_ink, value_ink) = match (available, inverted) {
        (false, _) => (
            menu_palette().ink_unavailable,
            menu_palette().ink_unavailable,
        ),
        (true, true) => (menu_palette().ink_on_sand, menu_palette().ink_on_sand),
        (true, false) => (menu_palette().ink, menu_palette().ink_muted),
    };
    let text_top = (middle - ui.text_line_height() / 2.0).round();
    draw.with_clip_rect_intersect(
        at,
        [max[0] - MENU_ROW_TEXT_RIGHT_PADDING_PX, max[1]],
        || {
            draw.add_text([at[0] + text_left, text_top], ink(label_ink), label);
        },
    );
    if let Some(value) = value {
        let value_width = ui.calc_text_size(value)[0];
        draw.add_text(
            [
                max[0] - MENU_ROW_TEXT_RIGHT_PADDING_PX - value_width,
                text_top,
            ],
            ink(value_ink),
            value,
        );
    }
    clicked
}

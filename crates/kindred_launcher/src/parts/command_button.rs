use eframe::egui::{FontId, Response, Role, Sense, Ui, WidgetInfo, pos2, vec2};

use crate::motion::sweep_toward;
use crate::palette::{ink, ink_muted, ink_on_sand, ink_unavailable};
use crate::parts::{
    label_job, paint_button_border, paint_button_ground, paint_in_two_inks, paint_label_mark,
    paint_sweep_fill, paint_unavailable_ground,
};
use crate::style::medium_family;
use crate::theme::controls;

const COMMAND_LABEL_SIZE_PX: f32 = 15.0;
const COMMAND_LETTER_SPACING_EM: f32 = 0.32;
const COMMAND_LEFT_PADDING_PX: f32 = 22.0;
const COMMAND_SQUARE_SIDE_PX: f32 = 9.0;
const COMMAND_SQUARE_TO_TEXT_PX: f32 = 14.0;
const COMMAND_SHADOW_OFFSET_PX: f32 = 5.0;
const SELECTION_SWEEP_SALT: &str = "command-sweep";

/// A main command such as PLAY or START: a sand block with dark ink and a hard offset shadow when `inverted`,
/// an outline otherwise. Hovering inverts it, the fill sweeping in from the left; a disabled one is hatched
/// and greyed.
pub fn command_button(
    ui: &mut Ui,
    label: &str,
    size: (f32, f32),
    inverted: bool,
    enabled: bool,
) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(vec2(size.0, size.1), sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let filled = enabled && (inverted || response.hovered());
    let sweep = sweep_toward(ui, response.id.with(SELECTION_SWEEP_SALT), filled);
    let painter = ui.painter();
    if !sweep.is_full() {
        if !enabled {
            paint_unavailable_ground(painter, rect);
        } else {
            paint_button_ground(painter, rect, response.hovered());
        }
        let border = if enabled {
            ink_muted()
        } else {
            ink_unavailable()
        };
        paint_button_border(painter, rect, border);
    }
    let covered = paint_sweep_fill(painter, rect, sweep, COMMAND_SHADOW_OFFSET_PX);
    let style = controls();
    let left_padding = COMMAND_LEFT_PADDING_PX * style.padding_scale;
    let square_x = rect.left() + left_padding + COMMAND_SQUARE_SIDE_PX / 2.0;
    let text_left = if style.has_mark() {
        rect.left() + left_padding + COMMAND_SQUARE_SIDE_PX + COMMAND_SQUARE_TO_TEXT_PX
    } else {
        rect.left() + left_padding
    };
    paint_in_two_inks(painter, rect, covered, |painter, on_sand| {
        let ink = if on_sand {
            ink_on_sand()
        } else if enabled {
            ink()
        } else {
            ink_unavailable()
        };
        paint_label_mark(
            painter,
            pos2(square_x, rect.center().y),
            COMMAND_SQUARE_SIDE_PX,
            ink,
        );
        let galley = painter.layout_job(label_job(
            label,
            FontId::new(COMMAND_LABEL_SIZE_PX, medium_family()),
            ink,
            COMMAND_LETTER_SPACING_EM,
        ));
        painter.galley(
            pos2(text_left, rect.center().y - galley.size().y / 2.0),
            galley,
            ink,
        );
    });
    response
}

use eframe::egui::{Response, Role, Sense, Ui, WidgetInfo};

use crate::palette::{ink, ink_muted, ink_unavailable};
use crate::parts::caps_galley;

/// A quiet control that is only its spaced-capital label: muted at rest, full ink under the pointer.
pub fn text_control(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let size = caps_galley(ui.painter(), label, ink()).size();
    let (rect, response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    let ink = match (enabled, response.hovered()) {
        (false, _) => ink_unavailable(),
        (true, true) => ink(),
        (true, false) => ink_muted(),
    };
    let galley = caps_galley(ui.painter(), label, ink);
    ui.painter().galley(rect.min, galley, ink);
    response
}

use imgui::Ui;

use crate::menu_view::parts::field_line::field_line_core;

/// A field keyed like `field_line` that reports only when Enter is pressed in it, so a game is asked once
/// per entry and not once per keystroke. Returns true on that Enter.
pub fn text_input_line(ui: &Ui, key: &str, text: &mut String) -> bool {
    field_line_core(ui, key, text, true)
}

use imgui::{Condition, Ui, WindowFlags};

use crate::menu_view::panel_view::PANEL_WINDOW_NAME;
use crate::menu_view::parts::paint_window_shadow;
use crate::menu_view::{PanelFrame, PanelView};

impl PanelView {
    /// The game's panels in one window in the menu's look. Returns what was drawn and what the player did, for
    /// the caller to hand to the game. Draws nothing until a schema has arrived.
    pub fn draw_window(&mut self, ui: &Ui, position: [f32; 2], size: [f32; 2]) -> PanelFrame {
        let mut frame = PanelFrame::default();
        if self.schema.is_none() {
            return frame;
        }
        ui.window(PANEL_WINDOW_NAME)
            .position(position, Condition::FirstUseEver)
            .size(size, Condition::FirstUseEver)
            .flags(WindowFlags::NO_TITLE_BAR | WindowFlags::NO_COLLAPSE)
            .build(|| {
                paint_window_shadow(ui);
                self.draw_body(ui, &mut frame);
            });
        frame
    }
}

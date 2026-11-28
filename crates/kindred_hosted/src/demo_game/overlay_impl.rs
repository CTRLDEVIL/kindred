use hudhook::RenderContext;
use hudhook::imgui::{Context, Io, Ui};
use kindred_hook::diagnostics::log_line;
use kindred_hook::overlay::OverlayGame;

use crate::demo_game::DemoGame;

const FRAMES_PER_LOG_LINE: u64 = 120;

impl OverlayGame for DemoGame {
    fn shows_game_menu(&self) -> bool {
        false
    }

    fn initialize(&mut self, _context: &mut Context, _render: &mut dyn RenderContext) {
        log_line("demo overlay: render initialize");
    }

    fn prepare_input(&mut self, _io: &mut Io, menu_visible: bool) -> bool {
        menu_visible
    }

    fn observe_window_message(&self, _message: u32, _wparam: usize, _lparam: isize) -> bool {
        false
    }

    fn on_frame(&mut self, _ui: &Ui) {
        self.frames += 1;
        self.pump_panels();
        if self.frames % FRAMES_PER_LOG_LINE == 1 {
            log_line(&format!(
                "demo overlay: render callback frame {}",
                self.frames
            ));
        }
    }

    fn on_visible_frame(&mut self, _ui: &Ui) {
        self.visible_frames += 1;
        if self.visible_frames % FRAMES_PER_LOG_LINE == 1 {
            log_line(&format!(
                "demo overlay: menu visible, visible frame {}",
                self.visible_frames
            ));
        }
    }

    fn draw_hud(&mut self, ui: &Ui) {
        ui.get_foreground_draw_list().add_text(
            [12.0, 12.0],
            [0.4, 1.0, 0.4, 1.0],
            "kindred hosted overlay",
        );
    }

    fn draw_settings(&mut self, ui: &Ui) {
        ui.text("hosted demo settings");
    }

    fn draw_extra_panel(&mut self, _ui: &Ui, _panel_id: u32, _open: &mut bool) {}
}

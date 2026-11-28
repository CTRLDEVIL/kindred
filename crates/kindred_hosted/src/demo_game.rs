use hudhook::RenderContext;
use hudhook::imgui::{Context, Io, Ui};
use kindred_hook::diagnostics::log_line;
use kindred_hook::menu::{
    AreaChangeRefusal, AreaEntry, CoOpStatus, ExtraPanel, FixEntry, FixOutcome, GameMenu,
    StoryJumpEntry,
};
use kindred_hook::overlay::OverlayGame;

const FRAMES_PER_LOG_LINE: u64 = 120;

pub(crate) struct DemoGame {
    frames: u64,
    visible_frames: u64,
}

impl DemoGame {
    pub(crate) fn new() -> Self {
        Self {
            frames: 0,
            visible_frames: 0,
        }
    }
}

impl GameMenu for DemoGame {
    fn co_op_status(&self) -> CoOpStatus {
        CoOpStatus {
            link: "hosted demo".to_owned(),
            connected: false,
            players: Vec::new(),
            ping_ms: None,
        }
    }

    fn areas(&self) -> Vec<AreaEntry> {
        Vec::new()
    }

    fn current_area(&self) -> Option<AreaEntry> {
        None
    }

    fn area_change_blocker(&self) -> Option<AreaChangeRefusal> {
        None
    }

    fn change_area(&self, _area: &AreaEntry) -> Result<(), String> {
        Err("no areas".to_owned())
    }

    fn go_to_partner(&self) -> Result<String, String> {
        Err("no partner".to_owned())
    }

    fn bring_partner(&self) -> Result<String, String> {
        Err("no partner".to_owned())
    }

    fn story_jumps(&self) -> Vec<StoryJumpEntry> {
        Vec::new()
    }

    fn run_story_jump(&self, _id: u32) -> Result<String, String> {
        Err("no jumps".to_owned())
    }

    fn fixes(&self) -> Vec<FixEntry> {
        Vec::new()
    }

    fn run_fix(&self, _id: u32) -> FixOutcome {
        FixOutcome::Done
    }

    fn status_lines(&self) -> Vec<String> {
        vec![format!("render callback frames: {}", self.frames)]
    }

    fn extra_panels(&self) -> Vec<ExtraPanel> {
        Vec::new()
    }
}

impl OverlayGame for DemoGame {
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

use kindred_hook::menu::{
    AreaChangeRefusal, AreaEntry, CoOpStatus, ExtraPanel, FixEntry, FixOutcome, GameMenu,
    StoryJumpEntry,
};

use crate::demo_game::DemoGame;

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

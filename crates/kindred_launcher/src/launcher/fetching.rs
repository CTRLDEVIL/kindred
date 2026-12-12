use eframe::egui::Context;

use kindred_launcher_core::GameProfile;

use crate::launcher::{Launcher, Session};
use crate::prerequisites::StepAction;
use crate::setup::identity;

impl<S: Session> Launcher<S> {
    pub fn refresh_prerequisites(&mut self) {
        let base_dir = self.game.as_ref().map(|game| {
            self.profile
                .prerequisites_dir(&game.game_dir, &self.settings)
        });
        self.prerequisites
            .replace(self.profile.prerequisites(), base_dir);
    }

    pub fn start_prerequisites(&mut self, ctx: &Context) {
        let repaint = ctx.clone();
        self.log.push("fetching extras...".to_owned());
        self.prerequisites
            .start(identity().user_agent(), move || repaint.request_repaint());
    }

    pub fn apply_prerequisite_action(&mut self, action: StepAction, ctx: &Context) {
        match action {
            StepAction::Fetch => self.start_prerequisites(ctx),
            StepAction::Cancel => self.prerequisites.cancel(),
            StepAction::None => {}
        }
    }

    pub fn tick_prerequisites(&mut self) {
        let lines = self.prerequisites.poll();
        self.log.extend(lines);
    }
}

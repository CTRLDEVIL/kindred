use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::LaunchMethod;
use kindred_launcher_core::setup::{SetupContext, SetupState, SetupStep};

use kindred_launcher_core::wine_path::home_text;

use crate::launcher::{Launcher, Session};
use crate::saved::setup_work_dir;
use crate::setup::identity;

impl<S: Session> Launcher<S> {
    pub fn setup_work_dir(&self) -> Option<std::path::PathBuf> {
        setup_work_dir(self.profile.game_id())
    }

    pub fn setup_context(&self) -> Option<SetupContext> {
        let game = self.game.as_ref()?;
        let mut context = SetupContext::new(
            game.game_dir.clone(),
            self.setup_work_dir()?,
            &identity().user_agent(),
        );
        context.exe = self
            .profile
            .exe_names()
            .first()
            .map(|name| game.game_dir.join(name).display().to_string())
            .unwrap_or_default();
        context.home = home_text();
        if let LaunchMethod::Custom(custom) = self.profile.launch_method(&self.settings) {
            context.wrapper = Some(game.wrapper_context(&custom, &self.settings));
        }
        Some(context)
    }

    pub fn refresh_setup(&mut self) {
        let saved = match (&self.game, self.setup_work_dir()) {
            (Some(game), Some(work_dir)) => SetupState::load(
                &work_dir.join(kindred_launcher_core::setup::SETUP_STATE_FILE_NAME),
                &game.game_dir,
            ),
            _ => SetupState::empty(std::path::Path::new("")),
        };
        self.game_setup
            .replace(self.profile.setup(&self.settings), &saved);
    }

    pub fn setup_needs_folder(&self) -> bool {
        self.game.is_none()
            && self
                .game_setup
                .steps()
                .iter()
                .any(|step| matches!(step, SetupStep::VerifyGameFiles(_)))
    }

    pub fn setup_can_start(&self) -> bool {
        !self.game_setup.running() && self.game.is_some() && self.setup_work_dir().is_some()
    }

    pub fn start_setup(&mut self) {
        let Some(context) = self.setup_context() else {
            return;
        };
        self.log.push("setting up...".to_owned());
        self.game_setup.start(context);
    }

    pub fn cancel_setup(&mut self) {
        self.game_setup.cancel();
    }

    pub fn tick_setup(&mut self) {
        let lines = self.game_setup.poll();
        self.log.extend(lines);
        if self.game_setup.take_launch()
            && let Err(error) = S::launch_after_setup(self)
        {
            self.log.push(format!("could not start the game: {error}"));
        }
    }
}

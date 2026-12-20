use std::path::Path;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::profile::LaunchMethod;
use kindred_launcher_core::setup::{SETUP_STATE_FILE_NAME, SetupContext, SetupState, SetupStep};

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
        context.prerequisites_dir = self
            .profile
            .prerequisites_dir(&game.game_dir, &self.settings);
        context.home = home_text();
        if let LaunchMethod::Custom(custom) = self.profile.launch_method(&self.settings) {
            context.wrapper = Some(game.wrapper_context(&custom, &self.settings));
        }
        Some(context)
    }

    pub fn refresh_setup(&mut self) {
        let work_dir = self.setup_work_dir();
        self.refresh_setup_in(work_dir.as_deref());
    }

    pub fn refresh_setup_in(&mut self, work_dir: Option<&Path>) {
        let saved = match (&self.game, work_dir) {
            (Some(game), Some(work_dir)) => {
                SetupState::load(&work_dir.join(SETUP_STATE_FILE_NAME), &game.game_dir)
            }
            _ => SetupState::empty(Path::new("")),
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
        !self.game_setup.running()
            && !self.updater.bootstrapping()
            && self.game.is_some()
            && self.setup_work_dir().is_some()
    }

    pub fn start_setup(&mut self) {
        let Some(context) = self.setup_context() else {
            return;
        };
        self.log.push("setting up...".to_owned());
        self.game_setup.start(context);
    }

    pub fn setup_can_skip(&self) -> bool {
        self.profile.allow_skip_setup() && self.setup_can_start()
    }

    pub fn skip_setup(&mut self) {
        if let Some(work_dir) = self.setup_work_dir() {
            self.skip_setup_in(&work_dir);
        }
    }

    pub fn skip_setup_in(&mut self, work_dir: &Path) {
        if !self.profile.allow_skip_setup() || self.game_setup.running() {
            return;
        }
        let Some(game) = &self.game else {
            return;
        };
        let path = work_dir.join(SETUP_STATE_FILE_NAME);
        let mut state = SetupState::load(&path, &game.game_dir);
        state.record_remaining(self.game_setup.steps());
        if let Err(error) = state.save(&path) {
            self.log.push(format!("could not skip setup: {error}"));
            return;
        }
        self.log.push("setup skipped".to_owned());
        self.game_setup.skip();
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

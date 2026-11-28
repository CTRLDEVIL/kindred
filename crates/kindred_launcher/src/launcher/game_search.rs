use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use eframe::egui::Context;
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::game_search::{
    SearchLimits, SearchOutcome, likely_search_roots, search_for_game,
};
use kindred_launcher_core::steam::steam_roots;

use crate::launcher::{Launcher, Session};
use crate::tasks::Task;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum GameSearchState {
    #[default]
    NotAsked,
    Declined,
    Searching,
    Found(Vec<PathBuf>),
    NothingFound,
}

#[derive(Default)]
pub struct GameSearch {
    pub state: GameSearchState,
    task: Option<Task<SearchOutcome>>,
    cancel: Arc<AtomicBool>,
}

impl<S: Session> Launcher<S> {
    pub fn offers_game_search(&self) -> bool {
        self.game.is_none() && !self.profile.marker_files().is_empty()
    }

    pub fn start_game_search(&mut self, ctx: &Context) {
        if self.game_search.task.is_some() {
            return;
        }
        let markers: Vec<&'static str> = self.profile.marker_files().to_vec();
        let cancel = Arc::new(AtomicBool::new(false));
        self.game_search.cancel = Arc::clone(&cancel);
        self.game_search.state = GameSearchState::Searching;
        self.log.push(format!(
            "searching this PC for {}...",
            self.profile.display_name()
        ));
        self.game_search.task = Some(Task::spawn(
            move || {
                let roots = likely_search_roots(dirs::home_dir().as_deref(), &steam_roots());
                search_for_game(&roots, &markers, SearchLimits::default(), &cancel)
            },
            ctx.clone(),
        ));
    }

    pub fn decline_game_search(&mut self) {
        self.game_search.state = GameSearchState::Declined;
    }

    pub fn stop_game_search(&mut self) {
        self.game_search.cancel.store(true, Ordering::Relaxed);
    }

    pub fn use_found_game_folder(&mut self, dir: &std::path::Path) {
        self.override_text = dir.display().to_string();
        self.apply_override();
        self.game_search.state = GameSearchState::Declined;
        self.log
            .push(format!("using the game folder {}", dir.display()));
    }

    pub fn tick_game_search(&mut self) {
        let Some(outcome) = self.game_search.task.as_ref().and_then(Task::try_take) else {
            return;
        };
        self.game_search.task = None;
        if outcome.ran_out_of_time {
            self.log
                .push("the search ran out of time before looking everywhere".to_owned());
        }
        self.game_search.state = if outcome.found.is_empty() {
            GameSearchState::NothingFound
        } else {
            GameSearchState::Found(outcome.found)
        };
    }
}

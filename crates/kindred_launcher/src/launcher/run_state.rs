use std::sync::mpsc;
use std::time::Instant;

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::{exe_names_running, open_url, steam_run_url};
use kindred_launcher_core::run_state::{TrackedRun, game_run_state};
use kindred_launcher_core::second_copy::{
    CopyCommand, SecondCopy, start_second_copy_logged, steam_game_command,
};

pub use kindred_launcher_core::run_state::GameRunState;

use crate::launcher::{GAME_POLL_SECONDS, Launcher, Session};
use crate::link_file::{clear_link, write_link};
use crate::setup::identity;
use crate::two_copies::WatchedCopy;

impl<S: Session> Launcher<S> {
    pub fn game_state(&self) -> GameRunState {
        let runs: Vec<TrackedRun> = self
            .two_copies
            .copies
            .iter()
            .map(|watched| TrackedRun {
                started_at: watched.started_at,
                exit: watched.exit,
            })
            .collect();
        game_run_state(&runs, self.game_seen_since, Instant::now())
    }

    pub fn start_game(&mut self, command: &CopyCommand, log_file_name: &str) -> Result<(), String> {
        let copy = start_second_copy_logged(command, identity(), log_file_name)?;
        self.track_copy(copy);
        Ok(())
    }

    pub fn start_steam_game(&mut self, args: &[String], log_file_name: &str) -> Result<(), String> {
        let game = self
            .game
            .clone()
            .filter(|game| game.exe_present())
            .ok_or_else(|| "Game not found".to_owned())?;
        if cfg!(windows) {
            let command = steam_game_command(&game, args);
            return match start_second_copy_logged(&command, identity(), log_file_name) {
                Ok(copy) => {
                    self.log.push(format!(
                        "game started as pid {}: {}",
                        copy.pid(),
                        copy.command_line
                    ));
                    self.track_copy(copy);
                    Ok(())
                }
                Err(error) => {
                    let note = format!("Game start failed: {error}");
                    self.log.push(format!("{note}: {}", command.shell_line()));
                    Err(note)
                }
            };
        }
        let url = steam_run_url(game.profile.steam_app_id(), args);
        match open_url(&url) {
            Ok(()) => {
                self.log
                    .push(format!("asked Steam to start the game: {url}"));
                Ok(())
            }
            Err(error) => {
                let note = format!("Steam failed: {error}");
                self.log.push(format!("{note}: {url}"));
                Err(note)
            }
        }
    }

    pub fn start_linked_game(
        &mut self,
        port: u16,
        name: &str,
        args: &[String],
        log_file_name: &str,
    ) -> Result<(), String> {
        let game_dir = self
            .game
            .as_ref()
            .map(|game| game.game_dir.clone())
            .ok_or_else(|| "Game not found".to_owned())?;
        if let Err(error) = write_link(self.profile, &game_dir, port, name) {
            let note = format!("Could not write the link file: {error}");
            self.log.push(note.clone());
            return Err(note);
        }
        let started = self.start_steam_game(args, log_file_name);
        if started.is_err() {
            self.clear_link();
        }
        started
    }

    pub fn clear_link(&mut self) {
        let Some(game_dir) = self.game.as_ref().map(|game| game.game_dir.clone()) else {
            return;
        };
        if let Err(error) = clear_link(self.profile, &game_dir) {
            self.log
                .push(format!("could not clear the link file: {error}"));
        }
    }

    pub fn track_copy(&mut self, copy: SecondCopy) {
        self.two_copies.games_started = true;
        self.two_copies.copies.push(WatchedCopy::new(copy));
    }

    pub fn poll_game(&mut self) {
        if self.game_poll.is_some() {
            return;
        }
        let exe_names: Vec<String> = self
            .profile
            .exe_names()
            .iter()
            .map(|name| (*name).to_owned())
            .collect();
        let (sender, receiver) = mpsc::channel();
        std::thread::spawn(move || {
            let names: Vec<&str> = exe_names.iter().map(String::as_str).collect();
            let _ = sender.send(exe_names_running(&names));
        });
        self.game_poll = Some(receiver);
    }

    pub fn take_game_poll(&mut self) {
        let Some(receiver) = self.game_poll.as_ref() else {
            return;
        };
        let running = match receiver.try_recv() {
            Ok(running) => running,
            Err(mpsc::TryRecvError::Empty) => return,
            Err(mpsc::TryRecvError::Disconnected) => {
                self.game_poll = None;
                return;
            }
        };
        self.game_poll = None;
        self.any_game_running = running;
        self.game_seen_since = match (running, self.game_seen_since) {
            (true, Some(since)) => Some(since),
            (true, None) => Some(Instant::now()),
            (false, _) => None,
        };
    }

    pub fn poll_game_when_due(&mut self, now_seconds: f64) {
        self.take_game_poll();
        if now_seconds - self.game_polled_at >= GAME_POLL_SECONDS {
            self.game_polled_at = now_seconds;
            self.poll_game();
        }
    }
}

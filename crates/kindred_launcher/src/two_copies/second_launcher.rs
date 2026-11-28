use std::fs::File;
use std::process::{Command, Stdio};

use kindred_launcher_core::steam::hide_console_window;

use crate::launcher::{DevArgs, Launcher, Session};
use crate::saved::logs_dir;
use crate::setup::identity;

const SECOND_LAUNCHER_OUTPUT_LOG_SUFFIX: &str = "second-launcher-output.log";

impl<S: Session> Launcher<S> {
    pub fn start_pair_with_second_launcher(&mut self, forms: &mut S::Forms) -> bool {
        if self.game.is_none() {
            self.note("the game was not found");
            return false;
        }
        if self.any_game_running {
            self.note("close the running game first");
            return false;
        }
        self.stop_two_copies();
        let ticket = match S::dev_host(self, forms) {
            Ok(ticket) => ticket,
            Err(error) => {
                self.note(&error);
                return false;
            }
        };
        match spawn_second_launcher(&ticket) {
            Ok(child) => {
                self.two_copies.second_launcher = Some(child);
                self.two_copies.games_started = true;
                self.dev = DevArgs::for_host_of_pair();
                self.note("second launcher started");
                true
            }
            Err(error) => {
                self.note(&format!("could not start the second launcher: {error}"));
                false
            }
        }
    }
}

fn spawn_second_launcher(ticket: &str) -> Result<std::process::Child, String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(exe);
    command.args(DevArgs::second_launcher_arguments(ticket));
    command.stdin(Stdio::null());
    match output_log() {
        Some((out, err)) => command.stdout(out).stderr(err),
        None => command.stdout(Stdio::null()).stderr(Stdio::null()),
    };
    hide_console_window(&mut command);
    command.spawn().map_err(|error| error.to_string())
}

fn output_log() -> Option<(File, File)> {
    let dir = logs_dir()?;
    std::fs::create_dir_all(&dir).ok()?;
    let name = format!(
        "{}-{SECOND_LAUNCHER_OUTPUT_LOG_SUFFIX}",
        identity().app_dir_name
    );
    let file = File::create(dir.join(name)).ok()?;
    let copy = file.try_clone().ok()?;
    Some((file, copy))
}

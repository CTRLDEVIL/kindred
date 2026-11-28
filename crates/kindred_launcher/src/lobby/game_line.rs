use crate::launcher::Launcher;
use crate::lobby::{LobbyGame, LobbyTone};

const MOD_LOAD_PATIENCE_SECONDS: f64 = 60.0;

pub fn own_game_line<S: LobbyGame>(launcher: &Launcher<S>) -> (String, LobbyTone) {
    let state = S::own_game_state(launcher);
    if let Some(ended) = launcher.own_copy_ended() {
        return (ended.describe(), LobbyTone::Bad);
    }
    if state.linked {
        return ("Linked".to_owned(), LobbyTone::Good);
    }
    if let Some(seconds) = launcher.own_copy_seconds_running() {
        return if seconds < MOD_LOAD_PATIENCE_SECONDS {
            (format!("Starting… {seconds:.0} s"), LobbyTone::Plain)
        } else {
            (format!("Not linked after {seconds:.0} s"), LobbyTone::Bad)
        };
    }
    match (launcher.lobby.started, state.running) {
        (_, true) => ("Not linked".to_owned(), LobbyTone::Plain),
        (true, false) if launcher.lobby.own_game_was_up => ("Closed".to_owned(), LobbyTone::Plain),
        (true, false) => ("Starting…".to_owned(), LobbyTone::Plain),
        (false, false) => ("Stopped".to_owned(), LobbyTone::Plain),
    }
}

use crate::launcher::Launcher;
use crate::lobby::{LobbyGame, LobbyTone};

const MOD_LOAD_PATIENCE_SECONDS: f64 = 60.0;

pub fn own_game_line<S: LobbyGame>(launcher: &Launcher<S>) -> (String, LobbyTone) {
    let state = S::own_game_state(launcher);
    if let Some(ended) = launcher.own_copy_ended() {
        return (format!("your game {}", ended.describe()), LobbyTone::Bad);
    }
    if state.linked {
        return ("running, the mod is loaded".to_owned(), LobbyTone::Good);
    }
    if let Some(seconds) = launcher.own_copy_seconds_running() {
        return if seconds < MOD_LOAD_PATIENCE_SECONDS {
            (
                format!("starting ({seconds:.0} s), the mod has not loaded yet"),
                LobbyTone::Plain,
            )
        } else {
            (
                format!("running for {seconds:.0} s, but the mod never loaded"),
                LobbyTone::Bad,
            )
        };
    }
    match (launcher.lobby.started, state.running) {
        (_, true) => (
            "running, the mod has not loaded".to_owned(),
            LobbyTone::Plain,
        ),
        (true, false) if launcher.lobby.own_game_was_up => {
            ("your game has closed".to_owned(), LobbyTone::Plain)
        }
        (true, false) => ("starting".to_owned(), LobbyTone::Plain),
        (false, false) => ("not running".to_owned(), LobbyTone::Plain),
    }
}

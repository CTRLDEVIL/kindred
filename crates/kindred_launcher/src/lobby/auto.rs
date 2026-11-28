use crate::launcher::Launcher;
use crate::lobby::{LobbyGame, press_start};
use crate::two_copies::CopyRole;

pub fn auto_pick_save<S: LobbyGame>(launcher: &mut Launcher<S>, role: CopyRole) {
    if !launcher.dev.auto_seat || role != CopyRole::Host || launcher.lobby.save.is_some() {
        return;
    }
    let first = launcher.lobby.saves.first().map(|save| save.id);
    if first.is_some() {
        launcher.lobby.choose_save(first);
    }
}

pub fn auto_ready<S: LobbyGame>(launcher: &mut Launcher<S>, role: CopyRole) {
    if !launcher.dev.auto_ready {
        return;
    }
    let can_start = S::can_start(launcher).is_ok();
    if launcher.lobby.auto_ready_wanted(role, can_start) {
        launcher.lobby.set_own_ready(true);
    }
}

pub fn auto_start<S: LobbyGame>(launcher: &mut Launcher<S>, role: CopyRole) {
    if !launcher.dev.auto_start || role != CopyRole::Host {
        return;
    }
    let can_start = S::can_start(launcher).is_ok();
    if launcher.lobby.start_allowed(role, can_start) {
        press_start(launcher);
    }
}

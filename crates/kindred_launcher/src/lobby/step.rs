use kindred_wire::{LobbyCharacter, LobbyPayload, LobbyReady, LobbySave, LobbyStart};

use crate::launcher::Launcher;
use crate::lobby::auto::{auto_pick_save, auto_ready, auto_start};
use crate::lobby::{LaunchRequest, LobbyGame, LobbyLinkView};
use crate::two_copies::CopyRole;

const GAME_STARTED_NOTE: &str = "Asked Steam to start your game.";

pub fn refresh_lobby_saves<S: LobbyGame>(launcher: &mut Launcher<S>) {
    let saves = S::scan_saves(launcher);
    launcher.lobby.saves = saves;
    let still_there = launcher
        .lobby
        .save
        .is_some_and(|id| launcher.lobby.saves.iter().any(|save| save.id == id));
    if !still_there && launcher.lobby.save.is_some() {
        launcher.lobby.choose_save(None);
    }
}

pub fn step_lobby<S: LobbyGame>(launcher: &mut Launcher<S>) {
    let Some(view) = S::link_view(launcher) else {
        launcher.lobby.partner_gone();
        return;
    };
    if view.in_process_pair {
        S::take_lobby_inbox(launcher);
        return;
    }
    let present = view.partner_line.is_some();
    match (present, launcher.lobby.partner_present) {
        (true, false) => launcher.lobby.partner_arrived(),
        (false, true) => launcher.lobby.partner_gone(),
        _ => {}
    }
    let inbox = S::take_lobby_inbox(launcher);
    if present {
        for payload in inbox {
            receive(launcher, &view, payload);
        }
    }
    auto_pick_save(launcher, view.role);
    settle_defaults(launcher, view.role);
    auto_ready(launcher, view.role);
    send_changes(launcher, view.role);
    auto_start(launcher, view.role);
}

pub fn press_ready<S: LobbyGame>(launcher: &mut Launcher<S>, ready: bool) {
    launcher.lobby.set_own_ready(ready);
}

pub fn press_start<S: LobbyGame>(launcher: &mut Launcher<S>) {
    let Some(view) = S::link_view(launcher) else {
        return;
    };
    let can_start = S::can_start(launcher).is_ok();
    if !launcher.lobby.start_allowed(view.role, can_start) {
        return;
    }
    let request = request_for(launcher, CopyRole::Host);
    S::send_lobby(
        launcher,
        LobbyPayload::Start(LobbyStart { mode: request.mode }),
    );
    start_game(launcher, &request);
}

fn receive<S: LobbyGame>(launcher: &mut Launcher<S>, view: &LobbyLinkView, payload: LobbyPayload) {
    match payload {
        LobbyPayload::Character(LobbyCharacter { index }) => {
            let save = launcher.lobby.save_entry().cloned();
            let role = view.role;
            let seats = S::seats();
            launcher.lobby.partner_picked(role, index, seats, |seat| {
                S::seat_allowed(seat, save.as_ref(), role)
            });
        }
        LobbyPayload::Ready(LobbyReady { ready, .. }) => launcher.lobby.set_partner_ready(ready),
        LobbyPayload::Save(LobbySave { save }) if view.role == CopyRole::Guest => {
            launcher.lobby.mirror_host_save(save);
        }
        LobbyPayload::Start(start) if view.role == CopyRole::Guest => {
            let can_start = S::can_start(launcher).is_ok();
            if !launcher.lobby.ready_allowed(CopyRole::Guest, can_start) {
                launcher.lobby.note = Some("The host started, but you are not ready.".to_owned());
                return;
            }
            let mut request = request_for(launcher, CopyRole::Guest);
            request.mode = start.mode;
            if let Err(error) = S::prepare_guest_save(launcher, &request) {
                launcher.lobby.note = Some(error);
                return;
            }
            start_game(launcher, &request);
        }
        LobbyPayload::Save(_) | LobbyPayload::Start(_) | LobbyPayload::GameReadiness(_) => {}
    }
}

fn settle_defaults<S: LobbyGame>(launcher: &mut Launcher<S>, role: CopyRole) {
    if role == CopyRole::Host && launcher.lobby.save.is_none() && !launcher.lobby.saves.is_empty() {
        let wanted = S::remembered_save(launcher);
        launcher.lobby.choose_save(wanted);
    }
    let save = launcher.lobby.save_entry().cloned();
    let seats = S::seats();
    launcher.lobby.default_own_seat(role, seats, |seat| {
        S::seat_allowed(seat, save.as_ref(), role)
    });
}

fn send_changes<S: LobbyGame>(launcher: &mut Launcher<S>, role: CopyRole) {
    if !launcher.lobby.partner_present {
        return;
    }
    if std::mem::take(&mut launcher.lobby.send_seat)
        && let Some(index) = launcher.lobby.own_seat
    {
        S::send_lobby(launcher, LobbyPayload::Character(LobbyCharacter { index }));
    }
    if std::mem::take(&mut launcher.lobby.send_save) && role == CopyRole::Host {
        let save = launcher.lobby.save;
        S::send_lobby(launcher, LobbyPayload::Save(LobbySave { save }));
    }
    if std::mem::take(&mut launcher.lobby.send_ready) {
        let ready = LobbyReady {
            ready: launcher.lobby.own_ready,
            mode: launcher.lobby.mode(),
            slot: None,
        };
        S::send_lobby(launcher, LobbyPayload::Ready(ready));
    }
}

fn request_for<S: LobbyGame>(launcher: &Launcher<S>, role: CopyRole) -> LaunchRequest {
    LaunchRequest {
        role,
        seat: launcher.lobby.own_seat,
        save: launcher.lobby.save,
        mode: launcher.lobby.mode(),
    }
}

fn start_game<S: LobbyGame>(launcher: &mut Launcher<S>, request: &LaunchRequest) {
    match S::launch(launcher, request) {
        Ok(()) => {
            launcher.lobby.started = true;
            launcher.lobby.note = Some(GAME_STARTED_NOTE.to_owned());
        }
        Err(error) => launcher.lobby.note = Some(error),
    }
}

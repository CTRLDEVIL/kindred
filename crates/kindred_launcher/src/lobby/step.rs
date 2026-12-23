use kindred_wire::{LobbyCharacter, LobbyPayload, LobbySave, LobbyStart};

use crate::launcher::Launcher;
use crate::lobby::auto::{auto_pick_save, auto_start};
use crate::lobby::{LaunchRequest, LobbyGame, LobbyLinkView};
use crate::two_copies::CopyRole;

const OWN_GAME_DIED_NOTE: &str = "Game ended before linking";
const PARTNER_STARTS_NOTE: &str = "Partner starting…";
const NO_SEAT_NOTE: &str = "Pick a character";
const HOST_LEFT_GAME_NOTE: &str = "Host left the game";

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
    launcher.lobby.seatless = S::seats().is_empty();
    launcher.lobby.drop_in_out = S::drop_in_out();
    resume_pending_start(launcher);
    let Some(view) = S::link_view(launcher) else {
        let own = S::own_game_state(launcher);
        if launcher.lobby.drop_in_out
            && launcher.lobby.last_role == Some(CopyRole::Guest)
            && (launcher.lobby.started
                || own.linked
                || own.running
                || launcher.two_copies.games_started)
        {
            launcher
                .log
                .push("lobby: link closed while guest was in-game; stopping guest game".to_owned());
            launcher.stop_games();
        }
        launcher.lobby.session_closed();
        return;
    };
    launcher.lobby.last_role = Some(view.role);
    if view.in_process_pair {
        S::take_lobby_inbox(launcher);
        return;
    }
    let present = view.partner_line.is_some() || !view.members.is_empty();
    match (present, launcher.lobby.partner_present) {
        (true, false) => launcher.lobby.partner_arrived(),
        (false, true) => launcher.lobby.partner_gone(),
        (true, true) if view.members.len() > launcher.lobby.member_count => {
            launcher.lobby.send_seat = true;
            launcher.lobby.send_save = true;
        }
        _ => {}
    }
    if present {
        launcher.lobby.member_count = view.members.len();
    }
    let inbox = S::take_lobby_inbox(launcher);
    if present {
        for payload in inbox {
            receive(launcher, &view, payload);
        }
    }
    let own = S::own_game_state(launcher);
    let guest_must_stop = launcher.lobby.drop_in_out
        && view.role == CopyRole::Guest
        && !view.host_in_game
        && (launcher.lobby.started
            || own.linked
            || own.running
            || launcher.two_copies.games_started);
    if guest_must_stop {
        launcher
            .log
            .push("lobby: host is not in-game; stopping guest game".to_owned());
        launcher.stop_games();
        launcher.lobby.started = false;
        launcher.lobby.own_game_was_up = false;
        launcher.lobby.pending_start = None;
        launcher.lobby.start_waits_for_own_game = None;
        launcher.lobby.note = Some(HOST_LEFT_GAME_NOTE.to_owned());
    } else if launcher.lobby.drop_in_out
        && view.role == CopyRole::Guest
        && view.host_in_game
        && launcher.lobby.note.as_deref() == Some(HOST_LEFT_GAME_NOTE)
    {
        launcher.lobby.note = None;
    } else {
        if own.linked {
            launcher.lobby.own_game_was_up = true;
            if launcher.lobby.drop_in_out {
                launcher.lobby.started = true;
            }
        }
        if launcher.lobby.drop_in_out && launcher.lobby.started {
            let ended = launcher.own_copy_ended().is_some()
                || (launcher.lobby.own_game_was_up && !own.linked && !own.running)
                || (!launcher.two_copies.games_started && !own.linked && !own.running);
            if ended {
                launcher.lobby.started = false;
                launcher.lobby.own_game_was_up = false;
                launcher.lobby.start_waits_for_own_game = None;
            }
        }
    }
    auto_pick_save(launcher, view.role);
    settle_defaults(launcher, view.role);
    send_changes(launcher, view.role);
    auto_start(launcher, view.role);
    send_start_once_own_game_is_up(launcher);
}

pub fn press_start<S: LobbyGame>(launcher: &mut Launcher<S>) {
    let Some(view) = S::link_view(launcher) else {
        return;
    };
    let can_start = S::can_start(launcher).is_ok();
    if !launcher.lobby.start_allowed(view.role, can_start) {
        return;
    }
    launcher.lobby.start_latched = false;
    let request = request_for(launcher, CopyRole::Host);
    begin_host_start(launcher, &request);
}

pub fn press_join_game<S: LobbyGame>(launcher: &mut Launcher<S>) {
    let Some(view) = S::link_view(launcher) else {
        return;
    };
    let can_start = S::can_start(launcher).is_ok();
    if !launcher
        .lobby
        .join_game_allowed(view.role, view.host_in_game, can_start)
    {
        return;
    }
    launcher.lobby.start_latched = false;
    if launcher.lobby.note.as_deref() == Some(HOST_LEFT_GAME_NOTE) {
        launcher.lobby.note = None;
    }
    let request = request_for(launcher, CopyRole::Guest);
    if let Err(error) = S::prepare_guest_save(launcher, &request) {
        launcher.lobby.note = Some(error);
        return;
    }
    start_game(launcher, &request);
}

fn begin_host_start<S: LobbyGame>(launcher: &mut Launcher<S>, request: &LaunchRequest) {
    if start_game(launcher, request) && !launcher.lobby.drop_in_out {
        launcher.lobby.start_waits_for_own_game = Some(request.mode);
    }
}

fn resume_pending_start<S: LobbyGame>(launcher: &mut Launcher<S>) {
    if launcher.payload_busy() {
        return;
    }
    let Some(request) = launcher.lobby.pending_start.take() else {
        return;
    };
    match request.role {
        CopyRole::Host => begin_host_start(launcher, &request),
        CopyRole::Guest => {
            if launcher.lobby.drop_in_out
                && !S::link_view(launcher).is_some_and(|view| view.host_in_game)
            {
                return;
            }
            start_game(launcher, &request);
        }
    }
}

fn send_start_once_own_game_is_up<S: LobbyGame>(launcher: &mut Launcher<S>) {
    let Some(mode) = launcher.lobby.start_waits_for_own_game else {
        return;
    };
    if launcher.own_copy_ended().is_some() {
        launcher.lobby.start_waits_for_own_game = None;
        launcher.lobby.started = false;
        launcher.lobby.note = Some(OWN_GAME_DIED_NOTE.to_owned());
        return;
    }
    if !S::own_game_state(launcher).linked {
        return;
    }
    launcher.lobby.start_waits_for_own_game = None;
    S::send_lobby(launcher, LobbyPayload::Start(LobbyStart { mode }));
    launcher.lobby.note = Some(PARTNER_STARTS_NOTE.to_owned());
    launcher
        .log
        .push("lobby: the host's game has linked; the guest was told to start".to_owned());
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
        LobbyPayload::Save(LobbySave { save }) if view.role == CopyRole::Guest => {
            launcher.lobby.mirror_host_save(save);
        }
        LobbyPayload::Start(start) if view.role == CopyRole::Guest => {
            if launcher.lobby.drop_in_out {
                return;
            }
            let can_start = S::can_start(launcher).is_ok();
            if !launcher
                .lobby
                .seat_and_save_valid(CopyRole::Guest, can_start)
            {
                let reason = S::can_start(launcher)
                    .err()
                    .unwrap_or_else(|| NO_SEAT_NOTE.to_owned());
                launcher.lobby.note = Some(format!("Can't start: {reason}"));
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
        LobbyPayload::Ready(_)
        | LobbyPayload::Save(_)
        | LobbyPayload::Start(_)
        | LobbyPayload::GameReadiness(_) => {}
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
}

fn request_for<S: LobbyGame>(launcher: &Launcher<S>, role: CopyRole) -> LaunchRequest {
    LaunchRequest {
        role,
        seat: launcher.lobby.own_seat,
        save: launcher.lobby.save,
        mode: launcher.lobby.mode(),
    }
}

fn start_game<S: LobbyGame>(launcher: &mut Launcher<S>, request: &LaunchRequest) -> bool {
    match S::launch(launcher, request) {
        Ok(()) => {
            launcher.two_copies.games_started = true;
            launcher.lobby.started = true;
            launcher.lobby.own_game_was_up = false;
            launcher.lobby.note = Some(S::started_note(launcher, request));
            true
        }
        Err(error) => {
            if launcher.payload_busy() {
                launcher.lobby.pending_start = Some(request.clone());
            } else {
                launcher.lobby.start_latched = true;
            }
            launcher.lobby.note = Some(error);
            false
        }
    }
}

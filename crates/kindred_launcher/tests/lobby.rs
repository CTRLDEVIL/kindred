use kindred_launcher::lobby::{LobbyState, SaveEntry, Seat};
use kindred_launcher::two_copies::CopyRole;
use kindred_launcher_core::banner_art::SeatFocus;

mod seatless {
    use kindred_launcher::lobby::{LaunchRequest, press_start, step_lobby};
    use kindred_launcher::two_copies::CopyRole;
    use kindred_wire::{LOBBY_MODE_NEW_GAME, LobbyPayload, LobbyStart};

    use crate::lobby_latch::{GUEST, INBOX, LAUNCHED, NO_PARTNER, SEATLESS, reset_thread_state};
    use crate::one_game::solo_launcher;

    #[test]
    fn host_and_guest_both_start_with_no_seat_and_no_save() {
        reset_thread_state();
        SEATLESS.set(true);
        let mut host = solo_launcher();
        step_lobby(&mut host);
        press_start(&mut host);
        GUEST.set(true);
        let mut guest = solo_launcher();
        INBOX.with_borrow_mut(|inbox| {
            inbox.push(LobbyPayload::Start(LobbyStart {
                mode: LOBBY_MODE_NEW_GAME,
            }));
        });
        step_lobby(&mut guest);
        let launched = LAUNCHED.take();
        let request = |role| LaunchRequest {
            role,
            seat: None,
            save: None,
            mode: LOBBY_MODE_NEW_GAME,
        };
        assert_eq!(
            launched,
            vec![request(CopyRole::Host), request(CopyRole::Guest)]
        );
    }

    #[test]
    fn a_seatless_host_cannot_start_while_no_partner_is_present() {
        reset_thread_state();
        SEATLESS.set(true);
        NO_PARTNER.set(true);
        let mut host = solo_launcher();
        step_lobby(&mut host);
        press_start(&mut host);
        assert!(LAUNCHED.take().is_empty());
        assert!(!host.lobby.start_allowed(CopyRole::Host, true));
    }
}

mod multi_peer {
    use eframe::egui::{CentralPanel, Context, RawInput, Rect, pos2};
    use kindred_launcher::lobby::{MemberStatus, draw_lobby_page, step_lobby};

    use crate::lobby_latch::{
        GUEST, MAX_PLAYERS, MEMBERS, NO_PARTNER, SEATLESS, reset_thread_state,
    };
    use crate::one_game::solo_launcher;

    fn member(slot: u8, name: &str, rtt_ms: Option<u32>) -> MemberStatus {
        MemberStatus {
            slot,
            name: name.to_owned(),
            rtt_ms,
            direct_path: true,
            in_game: false,
        }
    }

    #[test]
    fn step_lobby_tracks_multi_peer_member_joins_and_departures() {
        reset_thread_state();
        SEATLESS.set(true);
        NO_PARTNER.set(true);
        MAX_PLAYERS.set(16);
        MEMBERS.with_borrow_mut(|members| {
            members.push(member(1, "Guest1", Some(18)));
            members.push(member(2, "Guest2", Some(32)));
        });
        let mut launcher = solo_launcher();
        step_lobby(&mut launcher);
        assert!(launcher.lobby.partner_present);
        assert_eq!(launcher.lobby.member_count, 2);

        MEMBERS.with_borrow_mut(|members| {
            members.push(member(3, "Guest3", Some(45)));
        });
        step_lobby(&mut launcher);
        assert!(launcher.lobby.partner_present);
        assert_eq!(launcher.lobby.member_count, 3);

        MEMBERS.with_borrow_mut(|members| {
            members.retain(|m| m.slot != 2);
        });
        step_lobby(&mut launcher);
        assert!(launcher.lobby.partner_present);
        assert_eq!(launcher.lobby.member_count, 2);

        MEMBERS.with_borrow_mut(Vec::clear);
        step_lobby(&mut launcher);
        assert!(!launcher.lobby.partner_present);
        assert_eq!(launcher.lobby.member_count, 0);
    }

    #[test]
    fn multi_peer_lobby_renders_host_and_guest_rosters() {
        reset_thread_state();
        SEATLESS.set(true);
        MAX_PLAYERS.set(16);
        let mut launcher = solo_launcher();
        launcher.lobby.seatless = true;
        launcher.lobby.partner_present = true;

        MEMBERS.with_borrow_mut(|members| {
            *members = vec![
                member(1, "Guest1", Some(18)),
                member(2, "Guest2", Some(35)),
                member(3, "Guest3", None),
                member(4, "Guest4", Some(62)),
            ];
        });
        let ctx = Context::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1280.0, 720.0))),
            ..RawInput::default()
        };
        let mut output = ctx.run_ui(input.clone(), |ui| {
            CentralPanel::default().show(ui, |ui| {
                draw_lobby_page(ui, &mut launcher);
            });
        });
        output.textures_delta.clear();

        GUEST.set(true);
        MEMBERS.with_borrow_mut(|members| {
            *members = vec![
                member(0, "Host", Some(24)),
                member(2, "Guest2", Some(35)),
                member(3, "Guest3", None),
            ];
        });
        let mut output = ctx.run_ui(input, |ui| {
            CentralPanel::default().show(ui, |ui| {
                draw_lobby_page(ui, &mut launcher);
            });
        });
        output.textures_delta.clear();
    }
}

mod drop_in_out {
    use eframe::egui::{CentralPanel, Context, RawInput, Rect, pos2};
    use kindred_launcher::lobby::{
        LaunchRequest, MemberStatus, draw_lobby_page, press_join_game, press_start, step_lobby,
    };
    use kindred_launcher::two_copies::CopyRole;
    use kindred_wire::{LOBBY_MODE_NEW_GAME, LobbyPayload, LobbyStart};

    use crate::lobby_latch::{
        DROP_IN_OUT, GUEST, HOST_IN_GAME, INBOX, LAUNCHED, LINK_OPEN, MAX_PLAYERS, MEMBERS,
        NO_PARTNER, SEATLESS, SENT, reset_thread_state,
    };
    use crate::one_game::solo_launcher;

    fn member(slot: u8, name: &str, in_game: bool) -> MemberStatus {
        MemberStatus {
            slot,
            name: name.to_owned(),
            rtt_ms: Some(25),
            direct_path: true,
            in_game,
        }
    }

    #[test]
    fn host_can_start_solo_keep_running_when_guest_leaves_and_restart_after_exit() {
        reset_thread_state();
        SEATLESS.set(true);
        DROP_IN_OUT.set(true);
        NO_PARTNER.set(true);
        MAX_PLAYERS.set(16);

        let mut host = solo_launcher();
        step_lobby(&mut host);
        assert!(host.lobby.start_allowed(CopyRole::Host, true));

        press_start(&mut host);
        assert!(host.lobby.started);
        assert_eq!(
            LAUNCHED.take(),
            vec![LaunchRequest {
                role: CopyRole::Host,
                seat: None,
                save: None,
                mode: LOBBY_MODE_NEW_GAME,
            }]
        );

        host.session.own_running = true;
        host.session.own_linked = true;
        step_lobby(&mut host);
        assert!(SENT.take().is_empty());

        MEMBERS.with_borrow_mut(|members| members.push(member(1, "Guest1", true)));
        step_lobby(&mut host);
        assert!(host.lobby.partner_present);
        assert!(host.lobby.started);

        MEMBERS.with_borrow_mut(Vec::clear);
        step_lobby(&mut host);
        assert!(!host.lobby.partner_present);
        assert!(host.lobby.started);

        host.session.own_running = false;
        host.session.own_linked = false;
        step_lobby(&mut host);
        assert!(!host.lobby.started);
        assert!(host.lobby.start_allowed(CopyRole::Host, true));
    }

    #[test]
    fn guest_never_auto_launches_and_can_join_and_rejoin_while_host_is_in_game() {
        reset_thread_state();
        SEATLESS.set(true);
        DROP_IN_OUT.set(true);
        GUEST.set(true);
        HOST_IN_GAME.set(false);
        MAX_PLAYERS.set(16);
        MEMBERS.with_borrow_mut(|members| members.push(member(0, "Host", false)));

        let mut guest = solo_launcher();
        INBOX.with_borrow_mut(|inbox| {
            inbox.push(LobbyPayload::Start(LobbyStart {
                mode: LOBBY_MODE_NEW_GAME,
            }));
        });
        step_lobby(&mut guest);
        assert!(LAUNCHED.take().is_empty());
        assert!(!guest.lobby.started);
        assert!(!guest.lobby.join_game_allowed(CopyRole::Guest, false, true));

        press_join_game(&mut guest);
        assert!(LAUNCHED.take().is_empty());

        HOST_IN_GAME.set(true);
        MEMBERS.with_borrow_mut(|members| members[0].in_game = true);
        step_lobby(&mut guest);
        assert!(guest.lobby.join_game_allowed(CopyRole::Guest, true, true));

        press_join_game(&mut guest);
        assert!(guest.lobby.started);
        assert_eq!(LAUNCHED.take().len(), 1);
        assert!(!guest.lobby.join_game_allowed(CopyRole::Guest, true, true));

        guest.session.own_running = true;
        guest.session.own_linked = true;
        step_lobby(&mut guest);
        assert!(guest.lobby.started);

        guest.session.own_running = false;
        guest.session.own_linked = false;
        step_lobby(&mut guest);
        assert!(!guest.lobby.started);
        assert!(guest.lobby.partner_present);
        assert!(guest.lobby.join_game_allowed(CopyRole::Guest, true, true));

        press_join_game(&mut guest);
        assert!(guest.lobby.started);
        assert_eq!(LAUNCHED.take().len(), 1);
    }

    #[test]
    fn drop_in_out_lobby_renders_host_and_guest_controls_and_presence_states() {
        reset_thread_state();
        SEATLESS.set(true);
        DROP_IN_OUT.set(true);
        MAX_PLAYERS.set(16);
        HOST_IN_GAME.set(true);
        MEMBERS.with_borrow_mut(|members| {
            *members = vec![member(1, "Guest1", true), member(2, "Guest2", false)];
        });

        let mut launcher = solo_launcher();
        step_lobby(&mut launcher);
        let ctx = Context::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_max(pos2(0.0, 0.0), pos2(1280.0, 720.0))),
            ..RawInput::default()
        };
        let mut output = ctx.run_ui(input.clone(), |ui| {
            CentralPanel::default().show(ui, |ui| {
                draw_lobby_page(ui, &mut launcher);
            });
        });
        output.textures_delta.clear();

        GUEST.set(true);
        MEMBERS.with_borrow_mut(|members| {
            *members = vec![member(0, "Host", true), member(2, "Guest2", false)];
        });
        step_lobby(&mut launcher);
        let mut output = ctx.run_ui(input.clone(), |ui| {
            CentralPanel::default().show(ui, |ui| {
                draw_lobby_page(ui, &mut launcher);
            });
        });
        output.textures_delta.clear();

        MAX_PLAYERS.set(2);
        MEMBERS.with_borrow_mut(|members| {
            *members = vec![member(0, "Host", true)];
        });
        let mut output = ctx.run_ui(input, |ui| {
            CentralPanel::default().show(ui, |ui| {
                draw_lobby_page(ui, &mut launcher);
            });
        });
        output.textures_delta.clear();
    }

    #[test]
    fn guest_game_stops_when_host_exits_and_can_rejoin_when_host_returns() {
        reset_thread_state();
        SEATLESS.set(true);
        DROP_IN_OUT.set(true);
        GUEST.set(true);
        HOST_IN_GAME.set(true);
        MEMBERS.with_borrow_mut(|members| members.push(member(0, "Host", true)));

        let mut guest = solo_launcher();
        step_lobby(&mut guest);
        press_join_game(&mut guest);
        assert!(guest.lobby.started);
        assert!(guest.two_copies.games_started);
        assert_eq!(LAUNCHED.take().len(), 1);

        guest.session.own_running = true;
        guest.session.own_linked = true;
        step_lobby(&mut guest);
        assert!(guest.lobby.started);

        HOST_IN_GAME.set(false);
        MEMBERS.with_borrow_mut(|members| members[0].in_game = false);
        step_lobby(&mut guest);
        assert!(!guest.two_copies.games_started);
        assert!(guest.two_copies.copies.is_empty());
        assert!(!guest.lobby.started);
        assert!(!guest.lobby.own_game_was_up);
        assert_eq!(guest.lobby.pending_start, None);
        assert_eq!(guest.lobby.start_waits_for_own_game, None);
        assert_eq!(guest.lobby.note.as_deref(), Some("Host left the game"));
        assert!(guest.lobby.partner_present);
        assert!(!guest.lobby.join_game_allowed(CopyRole::Guest, false, true));

        guest.session.own_running = false;
        guest.session.own_linked = false;
        HOST_IN_GAME.set(true);
        MEMBERS.with_borrow_mut(|members| members[0].in_game = true);
        step_lobby(&mut guest);
        assert_eq!(guest.lobby.note, None);
        assert!(guest.lobby.join_game_allowed(CopyRole::Guest, true, true));

        press_join_game(&mut guest);
        assert!(guest.lobby.started);
        assert!(guest.two_copies.games_started);
        assert_eq!(LAUNCHED.take().len(), 1);
    }

    #[test]
    fn guest_game_stops_when_host_closes_lobby() {
        reset_thread_state();
        SEATLESS.set(true);
        DROP_IN_OUT.set(true);
        GUEST.set(true);
        HOST_IN_GAME.set(true);
        MEMBERS.with_borrow_mut(|members| members.push(member(0, "Host", true)));

        let mut guest = solo_launcher();
        step_lobby(&mut guest);
        assert_eq!(guest.lobby.last_role, Some(CopyRole::Guest));

        press_join_game(&mut guest);
        assert!(guest.two_copies.games_started);
        assert!(guest.lobby.started);
        assert_eq!(LAUNCHED.take().len(), 1);

        LINK_OPEN.set(false);
        step_lobby(&mut guest);
        assert!(!guest.two_copies.games_started);
        assert!(guest.two_copies.copies.is_empty());
        assert!(!guest.lobby.started);
        assert!(!guest.lobby.partner_present);
        assert_eq!(guest.lobby.last_role, None);
    }

    #[test]
    fn guest_pending_start_is_dropped_when_host_leaves_game() {
        reset_thread_state();
        SEATLESS.set(true);
        DROP_IN_OUT.set(true);
        GUEST.set(true);
        HOST_IN_GAME.set(false);
        MEMBERS.with_borrow_mut(|members| members.push(member(0, "Host", false)));

        let mut guest = solo_launcher();
        guest.lobby.pending_start = Some(LaunchRequest {
            role: CopyRole::Guest,
            seat: None,
            save: None,
            mode: LOBBY_MODE_NEW_GAME,
        });
        step_lobby(&mut guest);
        assert_eq!(guest.lobby.pending_start, None);
        assert!(LAUNCHED.take().is_empty());
        assert!(!guest.lobby.started);
        assert!(!guest.two_copies.games_started);
    }
}

const SEATS: [Seat; 2] = [
    Seat {
        id: 0,
        label: "Corvo",
        character_id: "corvo",
        focus: SeatFocus {
            x: 0.5,
            y: 0.5,
            height_share: 1.0,
        },
        glyph: None,
    },
    Seat {
        id: 1,
        label: "Emily",
        character_id: "emily",
        focus: SeatFocus {
            x: 0.5,
            y: 0.5,
            height_share: 1.0,
        },
        glyph: None,
    },
];

fn save(id: u32, seat: u8) -> SaveEntry {
    SaveEntry {
        id,
        label: format!("SLOT{id:02}"),
        detail: String::new(),
        seat: Some(seat),
    }
}

fn anything(_: u8) -> bool {
    true
}

#[test]
fn the_guest_cannot_take_the_hosts_seat() {
    let mut lobby = LobbyState::default();
    lobby.partner_arrived();
    lobby.partner_picked(CopyRole::Guest, 0, &SEATS, anything);
    assert!(!lobby.pick_seat(CopyRole::Guest, 0, anything));
    assert!(lobby.pick_seat(CopyRole::Guest, 1, anything));
    assert_eq!(lobby.own_seat, Some(1));
}

#[test]
fn a_guest_with_no_seat_gets_the_one_the_host_left() {
    let mut lobby = LobbyState::default();
    lobby.partner_arrived();
    lobby.partner_picked(CopyRole::Guest, 1, &SEATS, anything);
    lobby.default_own_seat(CopyRole::Guest, &SEATS, anything);
    assert_eq!(lobby.own_seat, Some(0));
}

#[test]
fn a_guest_holding_the_seat_the_host_takes_moves_to_the_other() {
    let mut lobby = LobbyState::default();
    lobby.partner_arrived();
    assert!(lobby.pick_seat(CopyRole::Guest, 0, anything));
    lobby.partner_picked(CopyRole::Guest, 0, &SEATS, anything);
    assert_eq!(lobby.own_seat, Some(1));
}

#[test]
fn the_hosts_seat_follows_the_chosen_saves_character() {
    let mut lobby = LobbyState {
        saves: vec![save(1, 1), save(2, 0)],
        ..LobbyState::default()
    };
    let allowed = |seat: u8| seat == 1;
    lobby.choose_save(Some(1));
    lobby.default_own_seat(CopyRole::Host, &SEATS, allowed);
    assert_eq!(lobby.own_seat, Some(1));
    lobby.choose_save(Some(2));
    let allowed = |seat: u8| seat == 0;
    lobby.default_own_seat(CopyRole::Host, &SEATS, allowed);
    assert_eq!(lobby.own_seat, Some(0));
}

#[test]
fn the_host_starts_alone_once_a_guest_with_a_seat_is_present() {
    let mut lobby = LobbyState {
        saves: vec![save(1, 0)],
        ..LobbyState::default()
    };
    lobby.choose_save(Some(1));
    lobby.default_own_seat(CopyRole::Host, &SEATS, anything);
    assert!(!lobby.start_allowed(CopyRole::Host, true));
    lobby.partner_arrived();
    assert!(!lobby.start_allowed(CopyRole::Host, true));
    lobby.partner_picked(CopyRole::Host, 1, &SEATS, anything);
    assert!(lobby.start_allowed(CopyRole::Host, true));
    assert!(!lobby.start_allowed(CopyRole::Host, false));
    assert!(!lobby.start_allowed(CopyRole::Guest, true));
}

#[test]
fn the_host_needs_a_save_when_there_are_saves_to_choose_from() {
    let mut lobby = LobbyState {
        saves: vec![save(1, 0)],
        own_seat: Some(0),
        ..LobbyState::default()
    };
    assert!(!lobby.seat_and_save_valid(CopyRole::Host, true));
    lobby.choose_save(Some(1));
    assert!(lobby.seat_and_save_valid(CopyRole::Host, true));
    lobby.saves.clear();
    lobby.choose_save(None);
    assert!(lobby.seat_and_save_valid(CopyRole::Host, true));
}

#[test]
fn two_players_on_one_seat_block_the_start() {
    let mut lobby = LobbyState {
        own_seat: Some(0),
        ..LobbyState::default()
    };
    lobby.partner_arrived();
    lobby.partner_picked(CopyRole::Host, 0, &SEATS, anything);
    assert!(!lobby.start_allowed(CopyRole::Host, true));
}

#[test]
fn a_partner_leaving_clears_their_seat_and_the_start() {
    let mut lobby = LobbyState::default();
    lobby.partner_arrived();
    lobby.partner_picked(CopyRole::Host, 1, &SEATS, anything);
    lobby.started = true;
    lobby.start_waits_for_own_game = Some(1);
    lobby.partner_gone();
    assert!(!lobby.started && !lobby.partner_present);
    assert_eq!(lobby.partner_seat, None);
    assert_eq!(lobby.start_waits_for_own_game, None);
}

#[test]
fn the_guest_never_has_a_start_of_its_own() {
    let mut lobby = LobbyState {
        own_seat: Some(0),
        ..LobbyState::default()
    };
    lobby.partner_arrived();
    lobby.partner_picked(CopyRole::Guest, 1, &SEATS, anything);
    assert!(lobby.seat_and_save_valid(CopyRole::Guest, true));
    assert!(!lobby.start_allowed(CopyRole::Guest, true));
}

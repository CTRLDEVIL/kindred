use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicUsize, Ordering};

use kindred_launcher::launcher::Launcher;
use kindred_launcher::lobby::{
    LaunchRequest, LobbyGame, LobbyLinkView, LobbyTone, MemberStatus, SaveEntry, Seat, press_start,
    step_lobby,
};
use kindred_launcher::two_copies::CopyRole;
use kindred_launcher_core::banner_art::SeatFocus;
use kindred_wire::LobbyPayload;

use crate::one_game::{SoloSession, solo_launcher};

const SEATS: [Seat; 2] = [
    Seat {
        id: 0,
        label: "First",
        character_id: "first",
        focus: SeatFocus {
            x: 0.5,
            y: 0.5,
            height_share: 1.0,
        },
        glyph: None,
    },
    Seat {
        id: 1,
        label: "Second",
        character_id: "second",
        focus: SeatFocus {
            x: 0.5,
            y: 0.5,
            height_share: 1.0,
        },
        glyph: None,
    },
];
const LAUNCH_FAILURE_TEXT: &str = "the game files are missing";
const FRAMES_WITH_A_FAILING_START: usize = 50;

thread_local! {
    pub static SEATLESS: Cell<bool> = const { Cell::new(false) };
    pub static DROP_IN_OUT: Cell<bool> = const { Cell::new(false) };
    pub static HOST_IN_GAME: Cell<bool> = const { Cell::new(false) };
    pub static NO_PARTNER: Cell<bool> = const { Cell::new(false) };
    pub static GUEST: Cell<bool> = const { Cell::new(false) };
    pub static LINK_OPEN: Cell<bool> = const { Cell::new(true) };
    pub static MAX_PLAYERS: Cell<usize> = const { Cell::new(2) };
    pub static MEMBERS: RefCell<Vec<MemberStatus>> = const { RefCell::new(Vec::new()) };
    pub static LAUNCHED: RefCell<Vec<LaunchRequest>> = const { RefCell::new(Vec::new()) };
    pub static INBOX: RefCell<Vec<LobbyPayload>> = const { RefCell::new(Vec::new()) };
    pub static SENT: RefCell<Vec<LobbyPayload>> = const { RefCell::new(Vec::new()) };
}

pub fn reset_thread_state() {
    SEATLESS.set(false);
    DROP_IN_OUT.set(false);
    HOST_IN_GAME.set(false);
    GUEST.set(false);
    LINK_OPEN.set(true);
    NO_PARTNER.set(false);
    MAX_PLAYERS.set(2);
    MEMBERS.take();
    LAUNCHED.take();
    INBOX.take();
    SENT.take();
}

static LAUNCH_ATTEMPTS: AtomicUsize = AtomicUsize::new(0);

impl LobbyGame for SoloSession {
    fn seats() -> &'static [Seat] {
        if SEATLESS.get() { &[] } else { &SEATS }
    }

    fn max_players() -> usize {
        MAX_PLAYERS.get()
    }

    fn drop_in_out() -> bool {
        DROP_IN_OUT.get()
    }

    fn scan_saves(_launcher: &Launcher<Self>) -> Vec<SaveEntry> {
        Vec::new()
    }

    fn remembered_save(_launcher: &Launcher<Self>) -> Option<u32> {
        None
    }

    fn seat_allowed(_seat: u8, _save: Option<&SaveEntry>, _role: CopyRole) -> bool {
        true
    }

    fn can_start(_launcher: &Launcher<Self>) -> Result<(), String> {
        Ok(())
    }

    fn launch(_launcher: &mut Launcher<Self>, request: &LaunchRequest) -> Result<(), String> {
        if SEATLESS.get() {
            LAUNCHED.with_borrow_mut(|launched| launched.push(request.clone()));
            return Ok(());
        }
        LAUNCH_ATTEMPTS.fetch_add(1, Ordering::SeqCst);
        Err(LAUNCH_FAILURE_TEXT.to_owned())
    }

    fn link_view(_launcher: &Launcher<Self>) -> Option<LobbyLinkView> {
        if !LINK_OPEN.get() {
            return None;
        }
        Some(LobbyLinkView {
            role: if GUEST.get() {
                CopyRole::Guest
            } else {
                CopyRole::Host
            },
            ticket: None,
            status_line: String::new(),
            status_tone: LobbyTone::Plain,
            own_name: "Own".to_owned(),
            partner_name: Some("Partner".to_owned()),
            partner_line: (!NO_PARTNER.get()).then(|| "Ready".to_owned()),
            partner_ping_ms: None,
            members: MEMBERS.with_borrow(Clone::clone),
            host_in_game: HOST_IN_GAME.get(),
            game_line: String::new(),
            game_tone: LobbyTone::Plain,
            in_process_pair: false,
        })
    }

    fn send_lobby(_launcher: &mut Launcher<Self>, payload: LobbyPayload) {
        SENT.with_borrow_mut(|sent| sent.push(payload));
    }

    fn take_lobby_inbox(_launcher: &mut Launcher<Self>) -> Vec<LobbyPayload> {
        INBOX.take()
    }

    fn leave_lobby(_launcher: &mut Launcher<Self>) {}
}

#[test]
fn a_failed_automatic_start_waits_for_the_user_instead_of_retrying_every_frame() {
    reset_thread_state();
    let mut launcher = solo_launcher();
    launcher.dev.auto_start = true;
    launcher.lobby.partner_present = true;
    launcher.lobby.partner_seat = Some(1);
    launcher.lobby.own_seat = Some(0);
    LAUNCH_ATTEMPTS.store(0, Ordering::SeqCst);
    for _ in 0..FRAMES_WITH_A_FAILING_START {
        step_lobby(&mut launcher);
    }
    assert_eq!(LAUNCH_ATTEMPTS.load(Ordering::SeqCst), 1);
    assert!(launcher.lobby.start_latched);
    assert_eq!(launcher.lobby.note.as_deref(), Some(LAUNCH_FAILURE_TEXT));
    press_start(&mut launcher);
    assert_eq!(LAUNCH_ATTEMPTS.load(Ordering::SeqCst), 2);
    for _ in 0..FRAMES_WITH_A_FAILING_START {
        step_lobby(&mut launcher);
    }
    assert_eq!(LAUNCH_ATTEMPTS.load(Ordering::SeqCst), 2);
}

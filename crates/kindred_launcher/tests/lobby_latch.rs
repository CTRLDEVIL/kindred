use std::sync::atomic::{AtomicUsize, Ordering};

use kindred_launcher::launcher::Launcher;
use kindred_launcher::lobby::{
    LaunchRequest, LobbyGame, LobbyLinkView, LobbyTone, SaveEntry, Seat, press_start, step_lobby,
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

static LAUNCH_ATTEMPTS: AtomicUsize = AtomicUsize::new(0);

impl LobbyGame for SoloSession {
    fn seats() -> &'static [Seat] {
        &SEATS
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

    fn launch(_launcher: &mut Launcher<Self>, _request: &LaunchRequest) -> Result<(), String> {
        LAUNCH_ATTEMPTS.fetch_add(1, Ordering::SeqCst);
        Err(LAUNCH_FAILURE_TEXT.to_owned())
    }

    fn link_view(_launcher: &Launcher<Self>) -> Option<LobbyLinkView> {
        Some(LobbyLinkView {
            role: CopyRole::Host,
            ticket: None,
            status_line: String::new(),
            status_tone: LobbyTone::Plain,
            own_name: "Own".to_owned(),
            partner_name: Some("Partner".to_owned()),
            partner_line: Some("Ready".to_owned()),
            partner_ping_ms: None,
            game_line: String::new(),
            game_tone: LobbyTone::Plain,
            in_process_pair: false,
        })
    }

    fn send_lobby(_launcher: &mut Launcher<Self>, _payload: LobbyPayload) {}

    fn take_lobby_inbox(_launcher: &mut Launcher<Self>) -> Vec<LobbyPayload> {
        Vec::new()
    }

    fn leave_lobby(_launcher: &mut Launcher<Self>) {}
}

#[test]
fn a_failed_automatic_start_waits_for_the_user_instead_of_retrying_every_frame() {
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

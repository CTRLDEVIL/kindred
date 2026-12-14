use eframe::egui::{Color32, Rect, Sense, Ui, pos2};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::banner_art::{SeatCharacter, SeatPicture, seat_pictures};

use crate::home::BannerArtState;
use crate::launcher::Launcher;
use crate::lobby::look_paint::lobby_style;
use crate::lobby::ruled_heading::lobby_heading;
use crate::lobby::seat_card::{SeatCard, draw_seat_card};
use crate::lobby::seat_ledger::{PingCell, SeatLedger};
use crate::lobby::{LobbyGame, LobbyLinkView, LobbyTone, Seat};
use crate::palette::{ink, not_ready, ready};
use crate::parts::StepDirection;
use crate::theme::controls;
use crate::two_copies::CopyRole;

const PLAYER_COUNT: usize = 2;
const HEADING_TO_CARDS_GAP_PX: f32 = 14.0;
const FRAMED_HEADING_TO_CARDS_GAP_PX: f32 = 16.0;
const CARD_GAP_PX: f32 = 28.0;
const PLAYERS_HEADING: &str = "Players";
const ROLE_NAMES: [&str; PLAYER_COUNT] = ["Host", "Guest"];
const OPEN_SEAT_TEXT: &str = "Open";
const WAITING_SEAT_TEXT: &str = "Waiting";

struct Occupant {
    seat: Option<u8>,
    name: Option<String>,
    status: Option<(String, Color32)>,
    ping: PingCell,
}

fn tone_ink(tone: LobbyTone) -> Color32 {
    match tone {
        LobbyTone::Good => ready(),
        LobbyTone::Bad => not_ready(),
        LobbyTone::Plain => ink(),
    }
}

fn measured_ping(view: &LobbyLinkView) -> PingCell {
    match view.partner_ping_ms {
        None => PingCell::Unknown,
        Some(0) => PingCell::Local,
        Some(millis) => PingCell::Millis(millis),
    }
}

fn occupants<S: LobbyGame>(
    launcher: &Launcher<S>,
    view: &LobbyLinkView,
) -> [Occupant; PLAYER_COUNT] {
    let host = view.role == CopyRole::Host;
    let own = Occupant {
        seat: launcher.lobby.own_seat,
        name: Some(view.own_name.clone()),
        status: Some((view.game_line.clone(), tone_ink(view.game_tone))),
        ping: if host {
            PingCell::Local
        } else {
            measured_ping(view)
        },
    };
    let partner_here = launcher.lobby.partner_present;
    let partner = Occupant {
        seat: launcher.lobby.partner_seat.filter(|_| partner_here),
        name: view.partner_name.clone().filter(|_| partner_here),
        status: view
            .partner_line
            .clone()
            .map(|line| (line, tone_ink(view.status_tone))),
        ping: if host {
            measured_ping(view)
        } else {
            PingCell::Local
        },
    };
    match view.role {
        CopyRole::Host => [own, partner],
        CopyRole::Guest => [partner, own],
    }
}

fn seat_after<S: LobbyGame>(
    launcher: &Launcher<S>,
    role: CopyRole,
    direction: StepDirection,
) -> Option<u8> {
    let seats = S::seats();
    let save = launcher.lobby.save_entry();
    let current = seats
        .iter()
        .position(|seat| Some(seat.id) == launcher.lobby.own_seat)
        .unwrap_or(0);
    (1..seats.len()).find_map(|offset| {
        let index = match direction {
            StepDirection::Forward => (current + offset) % seats.len(),
            StepDirection::Back => (current + seats.len() - offset) % seats.len(),
        };
        let seat = &seats[index];
        let taken = role == CopyRole::Guest && launcher.lobby.seat_taken_by_partner(seat.id);
        (S::seat_allowed(seat.id, save, role) && !taken).then_some(seat.id)
    })
}

pub fn draw_players<S: LobbyGame>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    view: &LobbyLinkView,
    main: Rect,
) {
    let seats = S::seats();
    let present = 1 + usize::from(launcher.lobby.partner_present);
    lobby_heading(
        ui,
        PLAYERS_HEADING,
        Some(&format!("{present} / {PLAYER_COUNT}")),
    );
    let frame = lobby_style().card_frame;
    let shadow = frame.map_or(0.0, |frame| frame.shadow_offset_px);
    let heading_gap = frame.map_or(HEADING_TO_CARDS_GAP_PX, |_| FRAMED_HEADING_TO_CARDS_GAP_PX);
    let cards_top = ui.cursor().top() + heading_gap;
    let window_width = ui.ctx().content_rect().width();
    let gap = lobby_style()
        .metrics
        .map_or(CARD_GAP_PX * controls().padding_scale, |metrics| {
            if metrics.is_narrow(window_width) {
                metrics.narrow.card_gap_px
            } else {
                metrics.card_gap_px
            }
        });
    let width = ((main.width() - shadow - gap) / PLAYER_COUNT as f32).max(0.0);
    let who = occupants(launcher, view);
    let game_id = launcher.profile.game_id();
    let key_art = match launcher.banner_art.state(ui.ctx(), game_id) {
        BannerArtState::Ready(art) => Some(art.colour),
        BannerArtState::Pending | BannerArtState::Missing => None,
    };
    let shown: Vec<Option<&Seat>> = who
        .iter()
        .enumerate()
        .map(|(index, occupant)| {
            let held = seats.iter().find(|seat| Some(seat.id) == occupant.seat);
            held.or_else(|| seats.get(index.min(seats.len().saturating_sub(1))))
        })
        .collect();
    let characters: Vec<Option<SeatCharacter>> = shown
        .iter()
        .map(|seat| {
            seat.map(|seat| SeatCharacter {
                id: seat.character_id,
                focus: seat.focus,
            })
        })
        .collect();
    let pictures = seat_pictures(&characters, |id| S::bundled_portrait(id).is_some());
    let mut stepped = None;
    for (index, occupant) in who.iter().enumerate() {
        let left = main.left() + index as f32 * (width + gap);
        let rect = Rect::from_min_max(
            pos2(left, cards_top),
            pos2(left + width, main.bottom() - shadow),
        );
        let you = (index == 0) == (view.role == CopyRole::Host);
        let picture = match pictures[index] {
            SeatPicture::Portrait { character_id, .. } => {
                launcher
                    .portrait_art
                    .texture(ui.ctx(), game_id, character_id, || {
                        S::bundled_portrait(character_id)
                    })
            }
            SeatPicture::KeyArt(_) => key_art.clone(),
        };
        let open_text = if view.role == CopyRole::Host && launcher.lobby.started {
            WAITING_SEAT_TEXT
        } else {
            OPEN_SEAT_TEXT
        };
        let card = SeatCard {
            number: index + 1,
            role: ROLE_NAMES[index],
            you,
            name: occupant.name.as_deref().unwrap_or(open_text),
            name_open: occupant.name.is_none(),
            glyph: shown[index].and_then(|seat| seat.glyph),
            ledger: SeatLedger {
                has_character: !seats.is_empty(),
                character: occupant
                    .seat
                    .and_then(|id| seats.iter().find(|seat| seat.id == id))
                    .map(|seat| seat.label),
                character_steps: you && seats.len() > 1,
                status: occupant
                    .status
                    .as_ref()
                    .map(|(text, color)| (text.as_str(), *color)),
                ping: match occupant.ping {
                    PingCell::Local => PingCell::Local,
                    PingCell::Millis(millis) => PingCell::Millis(millis),
                    PingCell::Unknown => PingCell::Unknown,
                },
            },
        };
        ui.allocate_rect(rect, Sense::hover());
        let step = draw_seat_card(ui, rect, &card, picture.as_ref(), pictures[index].crop());
        if you {
            stepped = step;
        }
    }
    if let Some(direction) = stepped
        && let Some(seat) = seat_after(launcher, view.role, direction)
    {
        let save = launcher.lobby.save_entry().cloned();
        launcher.lobby.pick_seat(view.role, seat, |id| {
            S::seat_allowed(id, save.as_ref(), view.role)
        });
    }
}

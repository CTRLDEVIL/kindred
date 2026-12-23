use eframe::egui::{Align2, Color32, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::banner_art::{SeatCharacter, SeatPicture, seat_pictures};

use crate::home::BannerArtState;
use crate::launcher::Launcher;
use crate::lobby::look_paint::lobby_style;
use crate::lobby::ruled_heading::lobby_heading;
use crate::lobby::seat_card::{SeatCard, draw_seat_card};
use crate::lobby::seat_ledger::{PingCell, SeatLedger};
use crate::lobby::{LobbyGame, LobbyLinkView, LobbyTone, Seat};
use crate::palette::{hairline, ink, ink_muted, ink_unavailable, not_ready, ready};
use crate::parts::{StepDirection, caps_galley, paint_label_mark};
use crate::style::body_font;
use crate::theme::controls;
use crate::two_copies::CopyRole;

const PLAYER_COUNT: usize = 2;
const HEADING_TO_CARDS_GAP_PX: f32 = 14.0;
const FRAMED_HEADING_TO_CARDS_GAP_PX: f32 = 16.0;
const CARD_GAP_PX: f32 = 28.0;
const PLAYERS_HEADING: &str = "Players";
const HOST_ROLE_NAME: &str = "Host";
const GUEST_ROLE_NAME: &str = "Guest";
const ROLE_NAMES: [&str; PLAYER_COUNT] = [HOST_ROLE_NAME, GUEST_ROLE_NAME];
const OPEN_SEAT_TEXT: &str = "Open";
const WAITING_SEAT_TEXT: &str = "Waiting";
const ROSTER_SCROLL_SALT: &str = "lobby-players-roster";
const ROSTER_ROW_HEIGHT_PX: f32 = 36.0;
const ROSTER_SIDE_PADDING_PX: f32 = 14.0;
const ROSTER_NUMBER_WIDTH_PX: f32 = 34.0;
const ROSTER_ROLE_WIDTH_PX: f32 = 64.0;
const ROSTER_YOU_GAP_PX: f32 = 12.0;
const ROSTER_YOU_MARK_SIDE_PX: f32 = 6.0;
const ROSTER_YOU_MARK_GAP_PX: f32 = 7.0;
const ROSTER_PING_WIDTH_PX: f32 = 72.0;
const ROSTER_STATUS_GAP_PX: f32 = 16.0;
const YOU_LABEL: &str = "You";
const IN_GAME_STATUS_TEXT: &str = "In game";
const IN_LOBBY_STATUS_TEXT: &str = "In lobby";
const LOCAL_PING_TEXT: &str = "Local";
const UNKNOWN_PING_TEXT: &str = "-";

struct Occupant {
    seat: Option<u8>,
    name: Option<String>,
    status: Option<(String, Color32)>,
    ping: PingCell,
}

struct RosterRow<'a> {
    role: &'static str,
    name: &'a str,
    you: bool,
    in_game: bool,
    ping: PingCell,
}

fn presence_status(in_game: bool) -> (String, Color32) {
    if in_game {
        (IN_GAME_STATUS_TEXT.to_owned(), ready())
    } else {
        (IN_LOBBY_STATUS_TEXT.to_owned(), ink_muted())
    }
}

fn tone_ink(tone: LobbyTone) -> Color32 {
    match tone {
        LobbyTone::Good => ready(),
        LobbyTone::Bad => not_ready(),
        LobbyTone::Plain => ink(),
    }
}

fn ping_cell_for(ping_ms: Option<u32>) -> PingCell {
    match ping_ms {
        None => PingCell::Unknown,
        Some(0) => PingCell::Local,
        Some(millis) => PingCell::Millis(millis),
    }
}

fn measured_ping(view: &LobbyLinkView) -> PingCell {
    ping_cell_for(view.partner_ping_ms)
}

fn roster_rows<'a>(
    view: &'a LobbyLinkView,
    own_in_game: bool,
    partner_present: bool,
) -> Vec<RosterRow<'a>> {
    let mut rows = Vec::new();
    match view.role {
        CopyRole::Host => {
            rows.push(RosterRow {
                role: HOST_ROLE_NAME,
                name: &view.own_name,
                you: true,
                in_game: own_in_game || view.host_in_game,
                ping: PingCell::Local,
            });
            if !view.members.is_empty() {
                for member in &view.members {
                    rows.push(RosterRow {
                        role: GUEST_ROLE_NAME,
                        name: &member.name,
                        you: false,
                        in_game: member.in_game,
                        ping: ping_cell_for(member.rtt_ms),
                    });
                }
            } else if partner_present && let Some(name) = view.partner_name.as_deref() {
                rows.push(RosterRow {
                    role: GUEST_ROLE_NAME,
                    name,
                    you: false,
                    in_game: false,
                    ping: measured_ping(view),
                });
            }
        }
        CopyRole::Guest => {
            let host_member = view.members.iter().find(|member| member.slot == 0);
            if let Some(host) = host_member {
                rows.push(RosterRow {
                    role: HOST_ROLE_NAME,
                    name: &host.name,
                    you: false,
                    in_game: host.in_game,
                    ping: PingCell::Local,
                });
            } else if partner_present && let Some(name) = view.partner_name.as_deref() {
                rows.push(RosterRow {
                    role: HOST_ROLE_NAME,
                    name,
                    you: false,
                    in_game: view.host_in_game,
                    ping: PingCell::Local,
                });
            }
            let own_ping = view
                .partner_ping_ms
                .or_else(|| host_member.and_then(|host| host.rtt_ms));
            rows.push(RosterRow {
                role: GUEST_ROLE_NAME,
                name: &view.own_name,
                you: true,
                in_game: own_in_game,
                ping: ping_cell_for(own_ping),
            });
            for member in view.members.iter().filter(|member| member.slot != 0) {
                rows.push(RosterRow {
                    role: GUEST_ROLE_NAME,
                    name: &member.name,
                    you: false,
                    in_game: member.in_game,
                    ping: ping_cell_for(member.rtt_ms),
                });
            }
        }
    }
    rows
}

fn draw_member_roster<S: LobbyGame>(
    ui: &mut Ui,
    launcher: &Launcher<S>,
    view: &LobbyLinkView,
    main: Rect,
) {
    let own_in_game = S::own_game_state(launcher).linked;
    let rows = roster_rows(view, own_in_game, launcher.lobby.partner_present);
    let present = rows.len();
    let capacity = S::max_players().max(present);
    lobby_heading(
        ui,
        PLAYERS_HEADING,
        Some(&format!("{present} / {capacity}")),
    );
    let frame = lobby_style().card_frame;
    let heading_gap = frame.map_or(HEADING_TO_CARDS_GAP_PX, |_| FRAMED_HEADING_TO_CARDS_GAP_PX);
    let list_top = ui.cursor().top() + heading_gap;
    let list_rect = Rect::from_min_max(pos2(main.left(), list_top), main.right_bottom());
    let row_height = ROSTER_ROW_HEIGHT_PX * controls().row_height_scale;
    let padding = ROSTER_SIDE_PADDING_PX * controls().padding_scale;
    let stroke = Stroke::new(1.0, hairline());
    ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| {
        ScrollArea::vertical()
            .id_salt(ROSTER_SCROLL_SALT)
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, row) in rows.iter().enumerate() {
                    let (rect, _) = ui.allocate_exact_size(
                        vec2(ui.available_width(), row_height),
                        Sense::hover(),
                    );
                    let painter = ui.painter();
                    painter.hline(rect.x_range(), rect.top() + 0.5, stroke);
                    if index + 1 == rows.len() {
                        painter.hline(rect.x_range(), rect.bottom() - 0.5, stroke);
                    }
                    let number = caps_galley(painter, &format!("{:02}", index + 1), ink_muted());
                    let number_left = rect.left() + padding;
                    painter.galley(
                        pos2(number_left, rect.center().y - number.size().y / 2.0),
                        number,
                        ink_muted(),
                    );
                    let role = caps_galley(painter, row.role, ink_muted());
                    let role_left = number_left + ROSTER_NUMBER_WIDTH_PX;
                    painter.galley(
                        pos2(role_left, rect.center().y - role.size().y / 2.0),
                        role,
                        ink_muted(),
                    );
                    let name_left = role_left + ROSTER_ROLE_WIDTH_PX;
                    let name_galley =
                        painter.layout_no_wrap(row.name.to_owned(), body_font(), ink());
                    let name_width = name_galley.size().x;
                    painter.galley(
                        pos2(name_left, rect.center().y - name_galley.size().y / 2.0),
                        name_galley,
                        ink(),
                    );
                    if row.you {
                        let mark_center = pos2(
                            name_left
                                + name_width
                                + ROSTER_YOU_GAP_PX
                                + ROSTER_YOU_MARK_SIDE_PX / 2.0,
                            rect.center().y,
                        );
                        paint_label_mark(painter, mark_center, ROSTER_YOU_MARK_SIDE_PX, ink());
                        let you = caps_galley(painter, YOU_LABEL, ink());
                        painter.galley(
                            pos2(
                                mark_center.x
                                    + ROSTER_YOU_MARK_SIDE_PX / 2.0
                                    + ROSTER_YOU_MARK_GAP_PX,
                                rect.center().y - you.size().y / 2.0,
                            ),
                            you,
                            ink(),
                        );
                    }
                    let ping_right = pos2(rect.right() - padding, rect.center().y);
                    let status_right = pos2(
                        ping_right.x - ROSTER_PING_WIDTH_PX - ROSTER_STATUS_GAP_PX,
                        rect.center().y,
                    );
                    let (status_text, status_color) = if row.in_game {
                        (IN_GAME_STATUS_TEXT, ready())
                    } else {
                        (IN_LOBBY_STATUS_TEXT, ink_muted())
                    };
                    let status_galley = caps_galley(painter, status_text, status_color);
                    let status_at = Align2::RIGHT_CENTER
                        .anchor_size(status_right, status_galley.size())
                        .min;
                    painter.galley(status_at, status_galley, status_color);
                    match row.ping {
                        PingCell::Local => {
                            let galley = caps_galley(painter, LOCAL_PING_TEXT, ink_muted());
                            let at = Align2::RIGHT_CENTER
                                .anchor_size(ping_right, galley.size())
                                .min;
                            painter.galley(at, galley, ink_muted());
                        }
                        PingCell::Millis(millis) => {
                            painter.text(
                                ping_right,
                                Align2::RIGHT_CENTER,
                                format!("{millis} ms"),
                                body_font(),
                                ink(),
                            );
                        }
                        PingCell::Unknown => {
                            painter.text(
                                ping_right,
                                Align2::RIGHT_CENTER,
                                UNKNOWN_PING_TEXT,
                                body_font(),
                                ink_unavailable(),
                            );
                        }
                    }
                }
            });
    });
}

fn occupants<S: LobbyGame>(
    launcher: &Launcher<S>,
    view: &LobbyLinkView,
) -> [Occupant; PLAYER_COUNT] {
    let host = view.role == CopyRole::Host;
    let drop_in_out = S::drop_in_out();
    let own_status = if drop_in_out {
        let own_in_game = S::own_game_state(launcher).linked || (host && view.host_in_game);
        Some(presence_status(own_in_game))
    } else {
        Some((view.game_line.clone(), tone_ink(view.game_tone)))
    };
    let own = Occupant {
        seat: launcher.lobby.own_seat,
        name: Some(view.own_name.clone()),
        status: own_status,
        ping: if host {
            PingCell::Local
        } else {
            measured_ping(view)
        },
    };
    let partner_here = launcher.lobby.partner_present;
    let partner_status = if drop_in_out {
        partner_here.then(|| {
            let in_game = view
                .members
                .first()
                .map_or(!host && view.host_in_game, |member| member.in_game);
            presence_status(in_game)
        })
    } else {
        view.partner_line
            .clone()
            .map(|line| (line, tone_ink(view.status_tone)))
    };
    let partner = Occupant {
        seat: launcher.lobby.partner_seat.filter(|_| partner_here),
        name: view.partner_name.clone().filter(|_| partner_here),
        status: partner_status,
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
    if S::max_players() > PLAYER_COUNT || view.members.len() > 1 {
        draw_member_roster(ui, launcher, view, main);
        return;
    }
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

use eframe::egui::{Color32, RichText, ScrollArea, Ui, vec2};

use crate::launcher::Launcher;
use crate::lobby::{LobbyGame, LobbyLinkView, LobbyTone, press_ready, press_start};
use crate::palette::{ink, ink_muted, not_ready, ready};
use crate::parts::{MenuValue, command_button, copy_line, fact_line, menu_row, section_heading};
use crate::style::{body_font, small_font};
use crate::two_copies::CopyRole;

const COMMAND_SIZE_PX: (f32, f32) = (176.0, 48.0);
const COMMAND_GAP_PX: f32 = 16.0;
const HEADING_GAP_PX: f32 = 12.0;
const SECTION_TOP_GAP_PX: f32 = 20.0;
const BUTTONS_TOP_GAP_PX: f32 = 24.0;
const ROW_GAP_PX: f32 = 4.0;
const TICKET_LINE_WIDTH_PX: f32 = 640.0;
const SAVE_LIST_SALT: &str = "lobby-save-list";
const READY_LABEL: &str = "Ready";
const START_LABEL: &str = "Start";
const LEAVE_LABEL: &str = "Leave";
const OWN_SEAT_TEXT: &str = "you";
const PARTNER_SEAT_TEXT: &str = "partner";
const NO_SAVES_TEXT: &str = "No saves were found; the game will open at its main menu.";
const PAIR_NOTE: &str = "Both copies were started by the dev action.";
const HOST_SAVE_NOTE: &str = "The host chooses the save.";

pub fn draw_lobby_page<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let Some(view) = S::link_view(launcher) else {
        return;
    };
    section_heading(ui, "Lobby", None);
    ui.add_space(HEADING_GAP_PX);
    draw_facts(ui, &view);
    if view.in_process_pair {
        ui.add_space(BUTTONS_TOP_GAP_PX);
        ui.label(
            RichText::new(PAIR_NOTE)
                .font(body_font())
                .color(ink_muted()),
        );
        draw_leave_only::<S>(ui, launcher);
        return;
    }
    ui.add_space(BUTTONS_TOP_GAP_PX);
    draw_buttons(ui, launcher, view.role);
    if let Some(note) = launcher.lobby.note.clone() {
        ui.add_space(HEADING_GAP_PX);
        ui.label(RichText::new(note).font(body_font()).color(ink_muted()));
    }
    draw_seats(ui, launcher, view.role);
    draw_saves(ui, launcher, view.role);
}

fn tone_ink(tone: LobbyTone) -> Color32 {
    match tone {
        LobbyTone::Good => ready(),
        LobbyTone::Bad => not_ready(),
        LobbyTone::Plain => ink(),
    }
}

fn draw_facts(ui: &mut Ui, view: &LobbyLinkView) {
    let role = match view.role {
        CopyRole::Host => "Host",
        CopyRole::Guest => "Guest",
    };
    fact_line(ui, "Role", ink_muted(), |ui| {
        ui.label(RichText::new(role).font(body_font()).color(ink()));
    });
    if let Some(ticket) = view.ticket.as_ref().filter(|_| view.role == CopyRole::Host) {
        fact_line(ui, "Ticket", ink_muted(), |ui| {
            copy_line(
                ui,
                "lobby-ticket",
                ticket,
                ticket,
                TICKET_LINE_WIDTH_PX,
                small_font(),
            );
        });
    }
    fact_line(ui, "Status", ink_muted(), |ui| {
        ui.label(
            RichText::new(&view.status_line)
                .font(body_font())
                .color(tone_ink(view.status_tone)),
        );
    });
    if let Some(partner) = &view.partner_line {
        fact_line(ui, "Partner", ink_muted(), |ui| {
            ui.label(RichText::new(partner).font(body_font()).color(ink()));
        });
    }
    fact_line(ui, "Game", ink_muted(), |ui| {
        ui.label(
            RichText::new(&view.game_line)
                .font(body_font())
                .color(tone_ink(view.game_tone)),
        );
    });
}

fn draw_seats<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    ui.add_space(SECTION_TOP_GAP_PX);
    section_heading(ui, "Character", None);
    ui.add_space(ROW_GAP_PX * 2.0);
    let save = launcher.lobby.save_entry().cloned();
    let mut picked = None;
    for seat in S::seats() {
        let allowed = S::seat_allowed(seat.id, save.as_ref(), role);
        let partner_has = launcher.lobby.seat_taken_by_partner(seat.id);
        let own = launcher.lobby.own_seat == Some(seat.id);
        let available = allowed && !(role == CopyRole::Guest && partner_has);
        let value = if own {
            MenuValue::Capitals(OWN_SEAT_TEXT)
        } else if partner_has {
            MenuValue::Capitals(PARTNER_SEAT_TEXT)
        } else {
            MenuValue::None
        };
        if menu_row(ui, seat.label, value, own, available).clicked() {
            picked = Some(seat.id);
        }
        ui.add_space(ROW_GAP_PX);
    }
    if let Some(seat) = picked {
        launcher
            .lobby
            .pick_seat(role, seat, |id| S::seat_allowed(id, save.as_ref(), role));
    }
}

fn draw_saves<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    ui.add_space(SECTION_TOP_GAP_PX);
    section_heading(ui, "Save", None);
    ui.add_space(ROW_GAP_PX * 2.0);
    if launcher.lobby.saves.is_empty() && role == CopyRole::Host {
        ui.label(
            RichText::new(NO_SAVES_TEXT)
                .font(body_font())
                .color(ink_muted()),
        );
        return;
    }
    if role == CopyRole::Guest {
        draw_host_save(ui, launcher);
        return;
    }
    let chosen = launcher.lobby.save;
    let mut picked = None;
    ScrollArea::vertical()
        .id_salt(SAVE_LIST_SALT)
        .auto_shrink([false, true])
        .show(ui, |ui| {
            for save in &launcher.lobby.saves {
                let clicked = menu_row(
                    ui,
                    &save.label,
                    MenuValue::Plain(&save.detail),
                    chosen == Some(save.id),
                    true,
                )
                .clicked();
                if clicked {
                    picked = Some(save.id);
                }
                ui.add_space(ROW_GAP_PX);
            }
        });
    if let Some(id) = picked {
        launcher.lobby.choose_save(Some(id));
        S::remember_save(launcher, Some(id));
    }
}

fn draw_host_save<S: LobbyGame>(ui: &mut Ui, launcher: &Launcher<S>) {
    let text = launcher.lobby.save.map_or_else(
        || HOST_SAVE_NOTE.to_owned(),
        |id| {
            launcher
                .lobby
                .save_entry()
                .map_or_else(|| S::save_name(id), |save| save.label.clone())
        },
    );
    ui.label(RichText::new(text).font(body_font()).color(ink()));
}

fn draw_buttons<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    let can_start = S::can_start(launcher).is_ok();
    let ready_ok = launcher.lobby.ready_allowed(role, can_start);
    let start_ok = launcher.lobby.start_allowed(role, can_start);
    let own_ready = launcher.lobby.own_ready;
    let mut leave = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(COMMAND_GAP_PX, 0.0);
        match role {
            CopyRole::Guest => {
                let button = command_button(
                    ui,
                    READY_LABEL,
                    COMMAND_SIZE_PX,
                    own_ready,
                    ready_ok || own_ready,
                );
                if button.clicked() {
                    press_ready(launcher, !own_ready);
                }
            }
            CopyRole::Host => {
                if command_button(ui, START_LABEL, COMMAND_SIZE_PX, true, start_ok).clicked() {
                    press_start(launcher);
                }
            }
        }
        leave = command_button(ui, LEAVE_LABEL, COMMAND_SIZE_PX, false, true).clicked();
    });
    if leave {
        S::leave_lobby(launcher);
    }
}

fn draw_leave_only<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    ui.add_space(BUTTONS_TOP_GAP_PX);
    if command_button(ui, LEAVE_LABEL, COMMAND_SIZE_PX, false, true).clicked() {
        S::leave_lobby(launcher);
    }
}

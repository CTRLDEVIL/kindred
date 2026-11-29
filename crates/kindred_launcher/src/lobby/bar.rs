use eframe::egui::{Align, Align2, Layout, Rect, Ui, UiBuilder, pos2, vec2};

use crate::launcher::Launcher;
use crate::lobby::{LobbyGame, LobbyLinkView, press_start};
use crate::palette::{band, ink_muted};
use crate::parts::{
    LINE_BUTTON_HEIGHT_PX, LineTone, caps_galley, command_button, copy_line, line_button,
    paint_double_rule,
};
use crate::style::{body_font, small_font};
use crate::theme::controls;
use crate::two_copies::{CopyRole, draw_stop_games_button};

const TICKET_LEFT_PX: f32 = 24.0;
const TICKET_TOP_PX: f32 = 24.0;
const TICKET_KEY_WIDTH_PX: f32 = 70.0;
const TICKET_KEY_TO_LINE_PX: f32 = 20.0;
const TICKET_LINE_WIDTH_PX: f32 = 470.0;
const TICKET_LINE_HEIGHT_PX: f32 = 33.0;
const ACTIONS_RIGHT_PX: f32 = 29.0;
const ACTIONS_TOP_PX: f32 = 18.0;
const ACTIONS_HEIGHT_PX: f32 = 52.0;
const ACTIONS_GAP_PX: f32 = 22.0;
const START_SIZE_PX: (f32, f32) = (196.0, 52.0);
const WAITING_SIZE_PX: (f32, f32) = (268.0, 52.0);
const NOTE_MIN_WIDTH_PX: f32 = 120.0;
const NOTE_GAP_PX: f32 = 24.0;
const TICKET_KEY: &str = "Ticket";
const CLOSE_LOBBY_LABEL: &str = "Close lobby";
const LEAVE_LABEL: &str = "Leave";
const START_LABEL: &str = "Start";
const WAITING_LABEL: &str = "Waiting for host";
const TICKET_COPY_SALT: &str = "lobby-ticket";
const PAIR_NOTE: &str = "Dev pair";

pub fn draw_lobby_bar<S: LobbyGame>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    view: &LobbyLinkView,
    bar: Rect,
) {
    ui.painter().rect_filled(bar, 0.0, band());
    paint_double_rule(ui.painter(), bar.x_range(), bar.top());
    let role = view.role;
    let scale = controls().padding_scale;
    let can_start = S::can_start(launcher).is_ok();
    let start_ok = launcher.lobby.start_allowed(role, can_start);
    let top = bar.top() + ACTIONS_TOP_PX;
    let actions = Rect::from_min_max(
        pos2(bar.left(), top),
        pos2(
            bar.right() - ACTIONS_RIGHT_PX * scale,
            top + ACTIONS_HEIGHT_PX,
        ),
    );
    let mut start = false;
    let mut leave = false;
    let actions_left = ui
        .scope_builder(
            UiBuilder::new()
                .max_rect(actions)
                .layout(Layout::right_to_left(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = ACTIONS_GAP_PX * scale;
                let first = if view.in_process_pair {
                    None
                } else if role == CopyRole::Host {
                    Some(command_button(
                        ui,
                        START_LABEL,
                        START_SIZE_PX,
                        true,
                        start_ok,
                    ))
                } else {
                    Some(command_button(
                        ui,
                        WAITING_LABEL,
                        WAITING_SIZE_PX,
                        true,
                        false,
                    ))
                };
                start = first.is_some_and(|button| button.clicked()) && role == CopyRole::Host;
                let label = if role == CopyRole::Host {
                    CLOSE_LOBBY_LABEL
                } else {
                    LEAVE_LABEL
                };
                let close = line_button(
                    ui,
                    label,
                    LineTone::Plain,
                    LINE_BUTTON_HEIGHT_PX,
                    None,
                    true,
                );
                leave = close.clicked();
                draw_stop_games_button(ui, launcher);
                ui.min_rect().left()
            },
        )
        .inner;
    let line_left =
        bar.left() + (TICKET_LEFT_PX + TICKET_KEY_WIDTH_PX + TICKET_KEY_TO_LINE_PX) * scale;
    let ticket = view
        .ticket
        .as_ref()
        .filter(|_| role == CopyRole::Host && !view.in_process_pair);
    let mut note_left = line_left;
    if let Some(ticket) = ticket {
        let line_width = TICKET_LINE_WIDTH_PX
            .min(actions_left - NOTE_GAP_PX - line_left)
            .max(0.0);
        let line_rect = Rect::from_min_size(
            pos2(line_left, bar.top() + TICKET_TOP_PX * scale),
            vec2(line_width, TICKET_LINE_HEIGHT_PX),
        );
        let key = caps_galley(ui.painter(), TICKET_KEY, ink_muted());
        let key_top = line_rect.center().y - key.size().y / 2.0;
        ui.painter().galley(
            pos2(bar.left() + TICKET_LEFT_PX * scale, key_top),
            key,
            ink_muted(),
        );
        ui.scope_builder(UiBuilder::new().max_rect(line_rect), |ui| {
            copy_line(
                ui,
                TICKET_COPY_SALT,
                ticket,
                ticket,
                line_width,
                body_font(),
            );
        });
        note_left = line_rect.right() + NOTE_GAP_PX;
    }
    let note = if view.in_process_pair {
        Some(PAIR_NOTE.to_owned())
    } else {
        launcher.lobby.note.clone()
    };
    let note_width = actions_left - NOTE_GAP_PX - note_left;
    if let Some(note) = note
        && note_width >= NOTE_MIN_WIDTH_PX
    {
        ui.painter().text(
            pos2(note_left, actions.center().y),
            Align2::LEFT_CENTER,
            note,
            small_font(),
            ink_muted(),
        );
    }
    if start {
        press_start(launcher);
    }
    if leave {
        S::leave_lobby(launcher);
    }
}

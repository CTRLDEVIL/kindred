use eframe::egui::{Align, Align2, Layout, Rect, Stroke, Ui, UiBuilder, pos2, vec2};
use kindred_ui_style::LobbyBarStyle;

use crate::launcher::Launcher;
use crate::lobby::look_paint::lobby_style;
use crate::lobby::ticket_bar::{
    BlockButtonKind, TICKET_BOX_HEIGHT_PX, TICKET_KEY_TO_BOX_PX, block_button, paint_ticket_key,
    ticket_box, ticket_key_width,
};
use crate::lobby::{LobbyGame, LobbyLinkView, press_join_game, press_start};
use crate::palette::{band, hairline, ink_muted};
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
const BLOCK_ACTIONS_NUDGE_PX: f32 = 0.5;
const BLOCK_START_SIZE_PX: (f32, f32) = (196.0, 46.0);
const BLOCK_CLOSE_SIZE_PX: (f32, f32) = (140.0, 42.0);
const BLOCK_START_TO_CLOSE_EXTRA_PX: f32 = 4.0;
const BLOCK_TICKET_LEFT_PX: f32 = 24.0;
const BLOCK_TICKET_WIDTH_PX: f32 = 520.0;
const WAITING_SIZE_PX: (f32, f32) = (268.0, 52.0);
const NOTE_MIN_WIDTH_PX: f32 = 120.0;
const NOTE_GAP_PX: f32 = 24.0;
const TICKET_KEY: &str = "Ticket";
const CLOSE_LOBBY_LABEL: &str = "Close lobby";
const LEAVE_LABEL: &str = "Leave";
const START_LABEL: &str = "Start";
const JOIN_GAME_LABEL: &str = "Join game";
const IN_GAME_LABEL: &str = "In game";
const WAITING_LABEL: &str = "Waiting for host";
const TICKET_COPY_SALT: &str = "lobby-ticket";
const PAIR_NOTE: &str = "Dev pair";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarAction {
    Start,
    JoinGame,
    None,
}

struct PrimaryButton {
    label: &'static str,
    enabled: bool,
    accent: bool,
    wide: bool,
    action: BarAction,
}

fn primary_button<S: LobbyGame>(
    launcher: &Launcher<S>,
    view: &LobbyLinkView,
    can_start: bool,
) -> PrimaryButton {
    let role = view.role;
    let start_ok = launcher.lobby.start_allowed(role, can_start);
    if !S::drop_in_out() {
        return match role {
            CopyRole::Host => PrimaryButton {
                label: START_LABEL,
                enabled: start_ok,
                accent: true,
                wide: false,
                action: BarAction::Start,
            },
            CopyRole::Guest => PrimaryButton {
                label: WAITING_LABEL,
                enabled: false,
                accent: false,
                wide: true,
                action: BarAction::None,
            },
        };
    }
    let own = S::own_game_state(launcher);
    let running = launcher.lobby.started || own.linked || own.running;
    if running {
        return PrimaryButton {
            label: IN_GAME_LABEL,
            enabled: false,
            accent: false,
            wide: false,
            action: BarAction::None,
        };
    }
    match role {
        CopyRole::Host => PrimaryButton {
            label: START_LABEL,
            enabled: start_ok,
            accent: true,
            wide: false,
            action: BarAction::Start,
        },
        CopyRole::Guest if view.host_in_game => PrimaryButton {
            label: JOIN_GAME_LABEL,
            enabled: launcher
                .lobby
                .join_game_allowed(role, view.host_in_game, can_start),
            accent: true,
            wide: false,
            action: BarAction::JoinGame,
        },
        CopyRole::Guest => PrimaryButton {
            label: WAITING_LABEL,
            enabled: false,
            accent: false,
            wide: true,
            action: BarAction::None,
        },
    }
}

pub fn draw_lobby_bar<S: LobbyGame>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    view: &LobbyLinkView,
    bar: Rect,
) {
    ui.painter().rect_filled(bar, 0.0, band());
    let blocks = lobby_style().bar == LobbyBarStyle::TicketBoxAndBlocks;
    if blocks {
        ui.painter()
            .hline(bar.x_range(), bar.top() + 0.5, Stroke::new(1.0, hairline()));
    } else {
        paint_double_rule(ui.painter(), bar.x_range(), bar.top());
    }
    let role = view.role;
    let scale = controls().padding_scale;
    let can_start = S::can_start(launcher).is_ok();
    let button = primary_button(launcher, view, can_start);
    let top = if blocks {
        bar.center().y - ACTIONS_HEIGHT_PX / 2.0 + BLOCK_ACTIONS_NUDGE_PX
    } else {
        bar.top() + ACTIONS_TOP_PX
    };
    let actions = Rect::from_min_max(
        pos2(bar.left(), top),
        pos2(
            bar.right() - ACTIONS_RIGHT_PX * scale,
            top + ACTIONS_HEIGHT_PX,
        ),
    );
    let narrow = lobby_style()
        .metrics
        .filter(|metrics| metrics.is_narrow(bar.width()));
    let start_width = narrow.map_or(BLOCK_START_SIZE_PX.0, |metrics| {
        metrics.narrow.start_width_px
    });
    let ticket_width = narrow.map_or(BLOCK_TICKET_WIDTH_PX, |metrics| {
        metrics.narrow.ticket_width_px
    });
    let mut clicked_action = BarAction::None;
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
                } else if blocks {
                    let kind = if button.accent {
                        BlockButtonKind::Accent
                    } else {
                        BlockButtonKind::Ghost
                    };
                    let size = if button.accent {
                        (start_width, BLOCK_START_SIZE_PX.1)
                    } else {
                        BLOCK_START_SIZE_PX
                    };
                    Some(block_button(ui, button.label, size, kind, button.enabled))
                } else {
                    let size = if button.wide {
                        WAITING_SIZE_PX
                    } else {
                        START_SIZE_PX
                    };
                    Some(command_button(ui, button.label, size, true, button.enabled))
                };
                if first.is_some_and(|response| response.clicked()) {
                    clicked_action = button.action;
                }
                let label = if role == CopyRole::Host {
                    CLOSE_LOBBY_LABEL
                } else {
                    LEAVE_LABEL
                };
                let close = if blocks {
                    ui.add_space(BLOCK_START_TO_CLOSE_EXTRA_PX);
                    block_button(ui, label, BLOCK_CLOSE_SIZE_PX, BlockButtonKind::Ghost, true)
                } else {
                    line_button(
                        ui,
                        label,
                        LineTone::Plain,
                        LINE_BUTTON_HEIGHT_PX,
                        None,
                        true,
                    )
                };
                leave = close.clicked();
                draw_stop_games_button(ui, launcher);
                ui.min_rect().left()
            },
        )
        .inner;
    let line_left = if blocks {
        bar.left() + BLOCK_TICKET_LEFT_PX + ticket_key_width(ui, TICKET_KEY) + TICKET_KEY_TO_BOX_PX
    } else {
        bar.left() + (TICKET_LEFT_PX + TICKET_KEY_WIDTH_PX + TICKET_KEY_TO_LINE_PX) * scale
    };
    let ticket = view
        .ticket
        .as_ref()
        .filter(|_| role == CopyRole::Host && !view.in_process_pair);
    let mut note_left = line_left;
    if let Some(ticket) = ticket
        && blocks
    {
        let box_width = ticket_width
            .min(actions_left - NOTE_GAP_PX - line_left)
            .max(0.0);
        let box_rect = Rect::from_min_size(
            pos2(line_left, bar.center().y - TICKET_BOX_HEIGHT_PX / 2.0),
            vec2(box_width, TICKET_BOX_HEIGHT_PX),
        );
        paint_ticket_key(
            ui,
            pos2(bar.left() + BLOCK_TICKET_LEFT_PX, bar.center().y),
            TICKET_KEY,
        );
        ticket_box(ui, TICKET_COPY_SALT, box_rect, ticket);
        note_left = box_rect.right() + NOTE_GAP_PX;
    } else if let Some(ticket) = ticket {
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
    match clicked_action {
        BarAction::Start => press_start(launcher),
        BarAction::JoinGame => press_join_game(launcher),
        BarAction::None => {}
    }
    if leave {
        S::leave_lobby(launcher);
    }
}

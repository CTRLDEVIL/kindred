use eframe::egui::{RichText, ScrollArea, Ui};

use crate::launcher::Launcher;
use crate::lobby::LobbyGame;
use crate::palette::{ink, ink_muted};
use crate::parts::{ControlLook, MenuValue, OptionNesting, menu_row, option_line, section_heading};
use crate::style::body_font;
use crate::two_copies::CopyRole;

const SAVE_LIST_SALT: &str = "lobby-menu-column";
const SAVES_TO_OPTIONS_GAP_PX: f32 = 26.0;
const HEADING_TO_ROWS_GAP_PX: f32 = 8.0;
const ROW_GAP_PX: f32 = 2.0;
const OPTIONS_HEADING: &str = "Options";
const NO_SAVES_TEXT: &str = "No saves";
const HOST_SAVE_NOTE: &str = "Host picks";

pub fn draw_left_column<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    ScrollArea::vertical()
        .id_salt(SAVE_LIST_SALT)
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            draw_saves(ui, launcher, role);
            draw_options(ui, launcher, role);
        });
}

fn draw_saves<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    section_heading(ui, S::saves_heading(), None);
    ui.add_space(HEADING_TO_ROWS_GAP_PX);
    if role == CopyRole::Guest {
        draw_host_save(ui, launcher);
        return;
    }
    if launcher.lobby.saves.is_empty() {
        ui.label(
            RichText::new(NO_SAVES_TEXT)
                .font(body_font())
                .color(ink_muted()),
        );
        return;
    }
    let chosen = launcher.lobby.save;
    let mut picked = None;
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
    if let Some(id) = picked {
        launcher.lobby.choose_save(Some(id));
        S::remember_save(launcher, Some(id));
    }
}

fn draw_host_save<S: LobbyGame>(ui: &mut Ui, launcher: &Launcher<S>) {
    let Some(save) = launcher.lobby.save_entry() else {
        ui.label(RichText::new(HOST_SAVE_NOTE).font(body_font()).color(ink()));
        return;
    };
    menu_row(ui, &save.label, MenuValue::Plain(&save.detail), true, true);
}

fn draw_options<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    let options = S::lobby_options(launcher);
    if options.is_empty() {
        return;
    }
    ui.add_space(SAVES_TO_OPTIONS_GAP_PX);
    section_heading(ui, OPTIONS_HEADING, None);
    ui.add_space(HEADING_TO_ROWS_GAP_PX);
    let look = if role == CopyRole::Host {
        ControlLook::Editable
    } else {
        ControlLook::ReadOnly
    };
    let mut changed = None;
    for (index, option) in options.iter().enumerate() {
        let mut on = option.on;
        let nesting = if option.nested {
            OptionNesting::Branch
        } else {
            OptionNesting::Top
        };
        if option_line(ui, &option.label, &mut on, look, nesting).changed() {
            changed = Some((index, on));
        }
    }
    if let Some((index, on)) = changed {
        S::set_lobby_option(launcher, index, on);
    }
}

use eframe::egui::{Response, RichText, ScrollArea, Ui};
use kindred_ui_style::{OptionRowStyle, SaveRowStyle};

use crate::launcher::Launcher;
use crate::lobby::LobbyGame;
use crate::lobby::block_options::block_option_row;
use crate::lobby::framed_saves::{FRAMED_SAVE_ROW_GAP_PX, framed_save_row};
use crate::lobby::look_paint::lobby_style;
use crate::lobby::ruled_heading::lobby_heading;
use crate::palette::{ink, ink_muted};
use crate::parts::{ControlLook, MenuValue, OptionNesting, menu_row, meter_line, option_line};
use crate::style::body_font;
use crate::two_copies::CopyRole;

const SAVE_LIST_SALT: &str = "lobby-menu-column";
const SAVES_TO_OPTIONS_GAP_PX: f32 = 26.0;
const HEADING_TO_ROWS_GAP_PX: f32 = 8.0;
const FRAMED_HEADING_TO_ROWS_GAP_PX: f32 = 10.0;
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
    lobby_heading(ui, S::saves_heading(), None);
    ui.add_space(heading_to_rows_gap());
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
    for (index, save) in launcher.lobby.saves.iter().enumerate() {
        let selected = chosen == Some(save.id);
        if save_row(ui, index + 1, &save.label, &save.detail, selected).clicked() {
            picked = Some(save.id);
        }
        ui.add_space(row_gap());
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
    save_row(ui, 1, &save.label, &save.detail, true);
}

fn save_row(ui: &mut Ui, number: usize, label: &str, detail: &str, selected: bool) -> Response {
    match lobby_style().save_rows {
        SaveRowStyle::FramedCard => framed_save_row(ui, number, label, detail, selected),
        SaveRowStyle::MenuBar => menu_row(ui, label, MenuValue::Plain(detail), selected, true),
    }
}

fn heading_to_rows_gap() -> f32 {
    match lobby_style().save_rows {
        SaveRowStyle::FramedCard => FRAMED_HEADING_TO_ROWS_GAP_PX,
        SaveRowStyle::MenuBar => HEADING_TO_ROWS_GAP_PX,
    }
}

fn row_gap() -> f32 {
    match lobby_style().save_rows {
        SaveRowStyle::FramedCard => FRAMED_SAVE_ROW_GAP_PX,
        SaveRowStyle::MenuBar => ROW_GAP_PX,
    }
}

fn draw_options<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>, role: CopyRole) {
    let options = S::lobby_options(launcher);
    let meters = S::lobby_meters(launcher);
    if options.is_empty() && meters.is_empty() {
        return;
    }
    ui.add_space(SAVES_TO_OPTIONS_GAP_PX);
    lobby_heading(ui, OPTIONS_HEADING, None);
    ui.add_space(heading_to_rows_gap());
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
        let row = match lobby_style().option_rows {
            OptionRowStyle::WordsOnRules => {
                block_option_row(ui, &option.label, &mut on, look, nesting)
            }
            OptionRowStyle::OnOffSquares => option_line(ui, &option.label, &mut on, look, nesting),
        };
        if row.changed() {
            changed = Some((index, on));
        }
    }
    if let Some((index, on)) = changed {
        S::set_lobby_option(launcher, index, on);
    }
    let mut metered = None;
    for (index, meter) in meters.iter().enumerate() {
        let mut percent = meter.percent;
        if meter_line(
            ui,
            &meter.label,
            &mut percent,
            meter.max_percent,
            meter.cells,
            look,
        ) {
            metered = Some((index, percent));
        }
    }
    if let Some((index, percent)) = metered {
        S::set_lobby_meter(launcher, index, percent);
    }
}

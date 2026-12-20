use std::path::Path;

use eframe::egui::{Color32, FontId, Id, Label, Response, RichText, Ui};

use crate::game_setup::draw_game_search;
use crate::launcher::Session;
use crate::palette::{ink, ink_muted, not_ready};

use crate::parts::{
    LINE_BUTTON_HEIGHT_PX, LineTone, UpdateLineState, caps_label, copy_line, fact_line, field_line,
    line_button, section_heading, update_line,
};
use crate::style::{body_font, small_font};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::install::ModStatus;

use crate::launcher::{Launcher, UpdateState};

#[cfg(test)]
mod tests {
    use super::{GameSectionVisibility, game_section_visibility};

    #[test]
    fn hides_install_section_and_windows_empty_proton_when_install_unsupported() {
        assert_eq!(
            game_section_visibility(false, true, false, false, false),
            GameSectionVisibility {
                install_section: false,
                proton_fact: false,
                buttons_row: false,
            }
        );
        assert_eq!(
            game_section_visibility(false, true, true, true, false),
            GameSectionVisibility {
                install_section: false,
                proton_fact: true,
                buttons_row: true,
            }
        );
        assert_eq!(
            game_section_visibility(false, false, false, true, false),
            GameSectionVisibility {
                install_section: false,
                proton_fact: true,
                buttons_row: true,
            }
        );
        assert_eq!(
            game_section_visibility(false, true, false, false, true),
            GameSectionVisibility {
                install_section: false,
                proton_fact: false,
                buttons_row: true,
            }
        );
        assert_eq!(
            game_section_visibility(true, true, false, false, false),
            GameSectionVisibility {
                install_section: true,
                proton_fact: true,
                buttons_row: true,
            }
        );
    }
}

const BUILD_FROM_SERVER_TEXT: &str = "From the build server";
const FOLDER_LINE_WIDTH_PX: f32 = 384.0;
const COPY_LINE_INSET_PX: f32 = 12.0;
const FOLDER_FIELD_WIDTH_PX: f32 = 360.0;
const FACTS_TOP_GAP_PX: f32 = 8.0;
const BUTTONS_TOP_GAP_PX: f32 = 16.0;
const INSTALL_HEADING_TOP_GAP_PX: f32 = 26.0;
const BUTTON_GAP_PX: f32 = 14.0;
const BUTTONS_LEFT_PX: f32 = 12.0;
const FOLDER_HINT: &str = "Game folder";
const FOLDER_EDITOR_SALT: &str = "settings-folder-editor";
const BUILD_PATH_MAX_CHARS: usize = 52;
const BUILD_PATH_HEAD_CHARS: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GameSectionVisibility {
    install_section: bool,
    proton_fact: bool,
    buttons_row: bool,
}

fn game_section_visibility(
    supports_install: bool,
    is_windows: bool,
    has_proton: bool,
    found: bool,
    busy: bool,
) -> GameSectionVisibility {
    GameSectionVisibility {
        install_section: supports_install,
        proton_fact: supports_install || !is_windows || has_proton,
        buttons_row: supports_install || found || busy,
    }
}

pub(super) fn draw_game_section<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    section_heading(ui, "Game", None);
    ui.add_space(FACTS_TOP_GAP_PX);
    let editor_id = Id::unique(FOLDER_EDITOR_SALT);
    let found = launcher
        .game
        .as_ref()
        .is_some_and(|game| game.exe_present());
    let editing = !found || ui.data(|data| data.get_temp::<bool>(editor_id).unwrap_or(false));
    draw_folder(ui, launcher, editing);
    let proton = launcher
        .game
        .as_ref()
        .and_then(|game| game.proton_prefix.as_ref())
        .map(|path| home_as_tilde(path));
    let visibility = game_section_visibility(
        launcher.profile.supports_install(),
        cfg!(windows),
        proton.is_some(),
        found,
        launcher.busy(),
    );
    if visibility.install_section {
        ui.add_space(INSTALL_HEADING_TOP_GAP_PX);
        section_heading(ui, "Install", None);
        ui.add_space(FACTS_TOP_GAP_PX);
        draw_mod_facts(ui, launcher, proton, visibility.proton_fact);
    } else {
        if editing {
            ui.add_space(FACTS_TOP_GAP_PX);
        }
        draw_runtime_facts(ui, launcher, proton, visibility.proton_fact);
    }
    if visibility.buttons_row {
        ui.add_space(BUTTONS_TOP_GAP_PX);
        if draw_buttons(ui, launcher, found, visibility.install_section) {
            ui.data_mut(|data| data.insert_temp(editor_id, !editing));
        }
    }
}

fn draw_folder<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>, editing: bool) {
    let shown = launcher.game.as_ref().map(|game| game.game_dir.clone());
    let found = launcher
        .game
        .as_ref()
        .is_some_and(|game| game.exe_present());
    match (&shown, found) {
        (Some(dir), true) => {
            let full = dir.display().to_string();
            let shown = folder_two_lines(&home_as_tilde(dir));
            fact_line(ui, "Folder", ink_muted(), |ui| {
                ui.add_space(-COPY_LINE_INSET_PX);
                copy_line(
                    ui,
                    "settings-folder",
                    &shown,
                    &full,
                    FOLDER_LINE_WIDTH_PX,
                    small_font(),
                );
            });
        }
        (Some(dir), false) => {
            let note = format!("No game in {}", dir.display());
            fact_line(ui, "Folder", not_ready(), |ui| {
                fact_text(ui, note, small_font(), not_ready());
            });
        }
        (None, _) => {
            fact_line(ui, "Folder", not_ready(), |ui| {
                fact_text(ui, "Not found: type the folder", body_font(), not_ready());
            });
            draw_game_search(ui, launcher, BUTTONS_LEFT_PX);
        }
    }
    if !editing {
        return;
    }
    fact_line(ui, "New folder", ink_muted(), |ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
        field_line(
            ui,
            &mut launcher.override_text,
            FOLDER_FIELD_WIDTH_PX,
            FOLDER_HINT,
            small_font(),
        );
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
        ui.add_space(BUTTONS_LEFT_PX);
        if line_button(
            ui,
            "Apply",
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            true,
        )
        .clicked()
        {
            launcher.apply_override();
        }
        if launcher.profile.uses_steam()
            && line_button(
                ui,
                "Find",
                LineTone::Plain,
                LINE_BUTTON_HEIGHT_PX,
                None,
                true,
            )
            .clicked()
        {
            launcher.find_game();
        }
        let idle = !launcher.busy();
        if line_button(
            ui,
            "Refresh",
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            idle,
        )
        .clicked()
        {
            launcher.refresh();
        }
    });
}

fn fact_text(ui: &mut Ui, text: impl Into<String>, font: FontId, ink: Color32) -> Response {
    ui.add(Label::new(RichText::new(text).font(font).color(ink)).truncate())
}

fn home_as_tilde(path: &Path) -> String {
    let shown = dirs::home_dir()
        .and_then(|home| {
            path.strip_prefix(home)
                .ok()
                .map(|rest| Path::new("~").join(rest))
        })
        .unwrap_or_else(|| path.to_path_buf());
    shown.display().to_string()
}

fn middle_cut(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= BUILD_PATH_MAX_CHARS {
        return text.to_owned();
    }
    let tail_len = BUILD_PATH_MAX_CHARS - BUILD_PATH_HEAD_CHARS - 1;
    let head: String = chars[..BUILD_PATH_HEAD_CHARS].iter().collect();
    let tail: String = chars[chars.len() - tail_len..].iter().collect();
    format!("{head}\u{2026}{tail}")
}

fn folder_two_lines(full: &str) -> String {
    match full.rfind(['/', '\\']) {
        Some(at) if at + 1 < full.len() => format!("{}\n{}", &full[..=at], &full[at + 1..]),
        _ => full.to_owned(),
    }
}

fn draw_mod_facts<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    proton: Option<String>,
    show_proton: bool,
) {
    let (mod_text, mod_ink) = mod_line(launcher);
    fact_line(ui, "Mod", ink_muted(), |ui| {
        fact_text(ui, mod_text, body_font(), mod_ink);
    });
    if let Some(ready) = ready_build(launcher).map(str::to_owned) {
        let updating = matches!(
            launcher.updater.state,
            UpdateState::Checking | UpdateState::Updating
        );
        let (text, state) = if launcher.busy() || updating {
            (format!("Updating to {ready}"), UpdateLineState::Running)
        } else if launcher.game.is_some() && launcher.profile.supports_install() {
            (format!("Build {ready} ready"), UpdateLineState::Offered)
        } else {
            (format!("Build {ready} ready"), UpdateLineState::Held)
        };
        let clicked = fact_line(ui, "Update", not_ready(), |ui| {
            ui.add_space(-COPY_LINE_INSET_PX);
            update_line(
                ui,
                "settings-game-update",
                &text,
                FOLDER_LINE_WIDTH_PX,
                state,
            )
            .clicked()
        });
        if clicked {
            let ctx = ui.ctx().clone();
            launcher.start_mod_update(&ctx);
        }
    }
    let (build_text, build_ink) = match &launcher.dll_source {
        Some(path) => (middle_cut(&home_as_tilde(path)), ink()),
        None if launcher.profile.game_payload().is_some() => {
            (BUILD_FROM_SERVER_TEXT.to_owned(), ink_muted())
        }
        None => (
            format!("No {} beside launcher", launcher.profile.hook_dll_name()),
            not_ready(),
        ),
    };
    fact_line(ui, "Build", ink_muted(), |ui| {
        fact_text(ui, build_text, small_font(), build_ink);
    });
    draw_runtime_facts(ui, launcher, proton, show_proton);
}

fn draw_runtime_facts<S: Session>(
    ui: &mut Ui,
    launcher: &Launcher<S>,
    proton: Option<String>,
    show_proton: bool,
) {
    if show_proton {
        fact_line(ui, "Proton", ink_muted(), |ui| match proton {
            Some(path) => fact_text(ui, path, small_font(), ink()),
            None => fact_text(ui, "None", body_font(), ink_muted()),
        });
    }
    let (process, process_ink) = process_line(launcher);
    fact_line(ui, "Process", ink_muted(), |ui| {
        fact_text(ui, process, body_font(), process_ink);
    });
}

fn mod_line<S: Session>(launcher: &Launcher<S>) -> (String, Color32) {
    if !launcher.profile.supports_install() {
        return ("Not built yet".to_owned(), ink_muted());
    }
    let build = installed_build(launcher);
    match launcher.mod_status {
        ModStatus::NotInstalled => ("Not installed".to_owned(), not_ready()),
        ModStatus::Current => (with_build("Installed", build), ink()),
        ModStatus::Outdated => (with_build("Installed, older", build), not_ready()),
        ModStatus::Foreign => (
            format!("Other {} in folder", launcher.profile.loader_dll_name()),
            not_ready(),
        ),
    }
}

fn with_build(state: &str, build: Option<&str>) -> String {
    match build {
        Some(build) => format!("{state}, build {build}"),
        None => state.to_owned(),
    }
}

fn installed_build<S: Session>(launcher: &Launcher<S>) -> Option<&str> {
    launcher
        .cards
        .iter()
        .find(|card| card.profile.game_id() == launcher.profile.game_id())
        .and_then(|card| card.installed_build.as_deref())
}

fn ready_build<S: Session>(launcher: &Launcher<S>) -> Option<&str> {
    launcher
        .cards
        .iter()
        .find(|card| card.profile.game_id() == launcher.profile.game_id())
        .and_then(|card| card.ready_build.as_deref())
}

fn process_line<S: Session>(launcher: &Launcher<S>) -> (&'static str, Color32) {
    let own = S::own_game_state(launcher);
    match (own.running, own.linked, launcher.any_game_running) {
        (true, true, _) => ("Linked", ink()),
        (true, false, _) => ("Running, not linked", not_ready()),
        (false, _, true) => ("Another copy running", not_ready()),
        (false, _, false) => ("Stopped", ink_muted()),
    }
}

fn draw_buttons<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    found: bool,
    show_install: bool,
) -> bool {
    let mut toggle_editor = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = eframe::egui::vec2(BUTTON_GAP_PX, BUTTON_GAP_PX);
        ui.add_space(BUTTONS_LEFT_PX);
        if show_install {
            let ctx = ui.ctx().clone();
            let has_game = launcher.game.is_some();
            let updating = matches!(
                launcher.updater.state,
                UpdateState::Checking | UpdateState::Updating
            );
            let idle = !launcher.busy() && !updating;
            let installed = matches!(
                launcher.mod_status,
                ModStatus::Current | ModStatus::Outdated
            );
            // An offered update is its own line among the facts; the button installs or reinstalls.
            let install_label = match launcher.mod_status {
                ModStatus::NotInstalled | ModStatus::Foreign => "Install",
                ModStatus::Outdated | ModStatus::Current => "Reinstall",
            };
            let can_change = has_game && idle && !launcher.any_game_running;
            if line_button(
                ui,
                install_label,
                LineTone::Plain,
                LINE_BUTTON_HEIGHT_PX,
                None,
                has_game && idle,
            )
            .clicked()
            {
                launcher.start_mod_update(&ctx);
            }
            if line_button(
                ui,
                "Uninstall",
                LineTone::Plain,
                LINE_BUTTON_HEIGHT_PX,
                None,
                can_change && installed,
            )
            .clicked()
            {
                launcher.start_uninstall(&ctx);
            }
        }
        if found
            && line_button(
                ui,
                "Change folder",
                LineTone::Plain,
                LINE_BUTTON_HEIGHT_PX,
                None,
                true,
            )
            .clicked()
        {
            toggle_editor = true;
        }
        if launcher.busy() {
            caps_label(ui, "Working", ink_muted());
        }
    });
    toggle_editor
}

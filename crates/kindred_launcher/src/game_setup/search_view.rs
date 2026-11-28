use std::path::PathBuf;

use eframe::egui::{RichText, Ui};
use kindred_launcher_core::GameProfile;

use crate::launcher::{GameSearchState, Launcher, Session};
use crate::palette::{ink, ink_muted, not_ready};
use crate::parts::text_control;
use crate::style::{body_font, small_font};

const CONTROL_GAP_PX: f32 = 14.0;
const SEARCH_LABEL: &str = "Search";
const NOT_NOW_LABEL: &str = "Not now";
const STOP_LABEL: &str = "Stop";
const USE_FOLDER_LABEL: &str = "Use this folder";
const SEARCH_AGAIN_LABEL: &str = "Search again";
const CHANGE_FOLDER_HINT: &str = "Or type the folder below";

enum SearchAction {
    None,
    Start,
    Decline,
    Stop,
    Use(PathBuf),
}

pub fn draw_game_search<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>, left_px: f32) {
    if !launcher.offers_game_search() {
        return;
    }
    let name = launcher.profile.display_name();
    let mut action = SearchAction::None;
    match launcher.game_search.state.clone() {
        GameSearchState::Declined => return,
        GameSearchState::NotAsked => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = CONTROL_GAP_PX;
                ui.add_space(left_px);
                line_text(ui, &format!("Search this PC for {name}?"));
                if text_control(ui, SEARCH_LABEL, true).clicked() {
                    action = SearchAction::Start;
                }
                if text_control(ui, NOT_NOW_LABEL, true).clicked() {
                    action = SearchAction::Decline;
                }
            });
        }
        GameSearchState::Searching => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = CONTROL_GAP_PX;
                ui.add_space(left_px);
                line_text(ui, &format!("Searching this PC for {name}…"));
                if text_control(ui, STOP_LABEL, true).clicked() {
                    action = SearchAction::Stop;
                }
            });
        }
        GameSearchState::Found(found) => {
            for dir in found {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = CONTROL_GAP_PX;
                    ui.add_space(left_px);
                    line_text(ui, &format!("Found {name} in {}", dir.display()));
                    if text_control(ui, USE_FOLDER_LABEL, true).clicked() {
                        action = SearchAction::Use(dir.clone());
                    }
                });
            }
            hint(ui, left_px, CHANGE_FOLDER_HINT, ink_muted());
        }
        GameSearchState::NothingFound => {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = CONTROL_GAP_PX;
                ui.add_space(left_px);
                ui.label(
                    RichText::new(format!("{name} was not found: type its folder below"))
                        .font(body_font())
                        .color(not_ready()),
                );
                if text_control(ui, SEARCH_AGAIN_LABEL, true).clicked() {
                    action = SearchAction::Start;
                }
            });
        }
    }
    match action {
        SearchAction::Start => {
            let ctx = ui.ctx().clone();
            launcher.start_game_search(&ctx);
        }
        SearchAction::Decline => launcher.decline_game_search(),
        SearchAction::Stop => launcher.stop_game_search(),
        SearchAction::Use(dir) => launcher.use_found_game_folder(&dir),
        SearchAction::None => {}
    }
}

fn line_text(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).font(body_font()).color(ink()));
}

fn hint(ui: &mut Ui, left_px: f32, text: &str, color: eframe::egui::Color32) {
    ui.horizontal(|ui| {
        ui.add_space(left_px);
        ui.label(RichText::new(text).font(small_font()).color(color));
    });
}

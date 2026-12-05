use eframe::egui::{Ui, UiBuilder};

use crate::launcher::Launcher;
use crate::lobby::LobbyGame;
use crate::lobby::bar::draw_lobby_bar;
use crate::lobby::layout::lobby_layout;
use crate::lobby::left_column::draw_left_column;
use crate::lobby::players::draw_players;

pub fn draw_lobby_page<S: LobbyGame>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let Some(view) = S::link_view(launcher) else {
        return;
    };
    let layout = lobby_layout(ui.max_rect(), ui.ctx().content_rect());
    if !view.in_process_pair {
        ui.scope_builder(UiBuilder::new().max_rect(layout.menu), |ui| {
            draw_left_column(ui, launcher, view.role);
        });
        ui.scope_builder(UiBuilder::new().max_rect(layout.main), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            draw_players(ui, launcher, &view, layout.main);
        });
    }
    ui.scope_builder(UiBuilder::new().max_rect(layout.bar), |ui| {
        draw_lobby_bar(ui, launcher, &view, layout.bar);
    });
}

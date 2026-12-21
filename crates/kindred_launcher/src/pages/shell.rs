use eframe::egui::{self, Frame, Margin, Rect, Ui, UiBuilder, pos2};

use crate::game_setup::draw_setup_page;
use crate::launcher::Launcher;
use crate::launcher::Screen;
use crate::launcher::Session;
use crate::motion::{mark_page, set_motion};
use crate::pages::downloads::draw_downloads_page;
use crate::pages::home::draw_home;
use crate::pages::logs::draw_logs;
use crate::pages::page_art::paint_page_art;
use crate::pages::top_bar::{TOP_BAR_HEIGHT_PX, draw_downloads_bar, draw_home_bar, draw_logs_bar};
use crate::pages::settings_advanced::draw_advanced_panel;
use crate::pages::update_changelog::draw_update_changelog_panel;
use crate::palette::ground;
use crate::parts::{DOUBLE_RULE_HEIGHT_PX, paint_double_rule, paint_grid_ground};

pub const SIDE_GUTTER_PX: f32 = 24.0;
const PAGE_TOP_GAP_PX: f32 = 16.0;
const PAGE_BOTTOM_GAP_PX: f32 = 16.0;

pub fn draw<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>, forms: &mut S::Forms) {
    set_motion(ui.ctx(), launcher.config.motion);
    if S::before_page(ui, launcher, forms) {
        return;
    }
    mark_page(ui, S::page_key(launcher, forms));
    egui::Panel::top("top-bar")
        .exact_size(TOP_BAR_HEIGHT_PX)
        .frame(bar_frame())
        .show_separator_line(false)
        .show(ui, |ui| match launcher.screen {
            Screen::Home => draw_home_bar(ui, launcher),
            Screen::Game => S::draw_game_bar(ui, launcher, forms),
            Screen::Logs => draw_logs_bar(ui, launcher),
            Screen::Downloads => draw_downloads_bar(ui, launcher),
        });
    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(ground()))
        .show(ui, |ui| {
            let whole = ui.max_rect();
            let painter = ui.painter();
            paint_double_rule(
                painter,
                whole.left() + SIDE_GUTTER_PX..=whole.right() - SIDE_GUTTER_PX,
                whole.top(),
            );
            let ground = Rect::from_min_max(
                pos2(whole.left(), whole.top() + DOUBLE_RULE_HEIGHT_PX),
                whole.right_bottom(),
            );
            paint_grid_ground(painter, ground);
            paint_page_art(painter, ground, launcher);
            let page = Rect::from_min_max(
                pos2(
                    ground.left() + SIDE_GUTTER_PX,
                    ground.top() + PAGE_TOP_GAP_PX,
                ),
                pos2(
                    ground.right() - SIDE_GUTTER_PX,
                    ground.bottom() - PAGE_BOTTOM_GAP_PX,
                ),
            );
            ui.scope_builder(UiBuilder::new().max_rect(page), |ui| {
                match launcher.screen {
                    Screen::Home => draw_home(ui, launcher, forms),
                    Screen::Game if launcher.game_setup.needs_setup() => {
                        draw_setup_page(ui, launcher)
                    }
                    Screen::Game => S::draw_game_page(ui, launcher, forms),
                    Screen::Logs => draw_logs(ui, launcher),
                    Screen::Downloads => draw_downloads_page(ui, launcher),
                }
            });
        });
    S::draw_overlays(ui, launcher, forms);
    draw_update_changelog_panel(ui, launcher);
    draw_advanced_panel(ui, launcher);
}

fn bar_frame() -> Frame {
    Frame::NONE
        .fill(ground())
        .inner_margin(Margin::symmetric(SIDE_GUTTER_PX as i8, 0))
}

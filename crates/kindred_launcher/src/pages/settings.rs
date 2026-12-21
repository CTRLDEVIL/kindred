use eframe::egui::{Rect, ScrollArea, Ui, UiBuilder, pos2};

use crate::launcher::Launcher;
use crate::launcher::{Session, SettingsSlot};
use crate::motion::page_section;
use crate::pages::settings_downloads::draw_downloads_section;
use crate::pages::settings_fields::{advanced_fields, draw_fields_section, shown_fields};
use crate::pages::settings_game::draw_game_section;
use crate::pages::settings_prerequisites::draw_prerequisites_section;
use crate::pages::settings_send_logs::draw_send_logs_section;
use crate::pages::settings_updates::draw_updates_section;
use crate::pages::settings_window::draw_window_section;
use crate::two_copies::{draw_two_copies_section, two_copies_shown};

const SETTINGS_LEFT_SHARE: f32 = 532.0 / 1084.0;
const SETTINGS_COLUMN_GAP_PX: f32 = 48.0;
const SETTINGS_SECTION_GAP_PX: f32 = 34.0;
const SETTINGS_TOP_GAP_PX: f32 = 4.0;

pub fn draw_settings<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>, forms: &mut S::Forms) {
    let whole = ui.max_rect();
    let left_width = (whole.width() - SETTINGS_COLUMN_GAP_PX) * SETTINGS_LEFT_SHARE;
    let top = whole.top() + SETTINGS_TOP_GAP_PX;
    let left = Rect::from_min_max(
        pos2(whole.left(), top),
        pos2(whole.left() + left_width, whole.bottom()),
    );
    let right = Rect::from_min_max(
        pos2(left.right() + SETTINGS_COLUMN_GAP_PX, top),
        whole.right_bottom(),
    );
    ui.scope_builder(UiBuilder::new().max_rect(left), |ui| {
        ScrollArea::vertical()
            .id_salt("settings-left")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                page_section(ui, 0, |ui| draw_game_section(ui, launcher));
                let fields = shown_fields(launcher);
                let has_advanced = !advanced_fields(launcher).is_empty();
                if !fields.is_empty() || has_advanced {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    page_section(ui, 3, |ui| {
                        draw_fields_section(ui, launcher, &fields, has_advanced)
                    });
                }
                if !launcher.prerequisites.is_empty() {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    page_section(ui, 2, |ui| draw_prerequisites_section(ui, launcher));
                }
                if S::has_settings_extra(SettingsSlot::LeftEnd, launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    S::draw_settings_extra(SettingsSlot::LeftEnd, ui, launcher, forms);
                }
            });
    });
    ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
        ScrollArea::vertical()
            .id_salt("settings-right")
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                page_section(ui, 1, |ui| draw_updates_section(ui, launcher));
                if S::has_settings_extra(SettingsSlot::RightMiddle, launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    S::draw_settings_extra(SettingsSlot::RightMiddle, ui, launcher, forms);
                }
                ui.add_space(SETTINGS_SECTION_GAP_PX);
                page_section(ui, 4, |ui| draw_window_section(ui, launcher));
                if launcher.has_downloads() {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    page_section(ui, 6, |ui| draw_downloads_section(ui, launcher));
                }
                if launcher.send_logs_shown() {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    page_section(ui, 5, |ui| draw_send_logs_section(ui, launcher));
                }
                if S::has_settings_extra(SettingsSlot::RightEnd, launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    S::draw_settings_extra(SettingsSlot::RightEnd, ui, launcher, forms);
                }
                if two_copies_shown(launcher) {
                    ui.add_space(SETTINGS_SECTION_GAP_PX);
                    draw_two_copies_section(ui, launcher, forms);
                }
            });
    });
}

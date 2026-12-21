use eframe::egui::{
    Align, Area, Color32, Id, Key, Layout, Order, Rect, ScrollArea, Sense, Stroke, Ui, UiBuilder,
    pos2,
};
use kindred_launcher_core::GameProfile;
use kindred_launcher_core::settings::SettingField;

use crate::launcher::{Launcher, Session};
use crate::pages::settings_fields::{FIELD_EDIT_SALT, advanced_fields, draw_field};
use crate::pages::update_changelog::{paint_panel_chrome, panel_rect_in};
use crate::palette::hairline;
use crate::parts::{LINE_BUTTON_HEIGHT_PX, LineTone, line_button, section_heading};

const PANEL_AREA_ID: &str = "advanced-settings-panel";
const SCROLL_ID: &str = "advanced-settings-body";
const PANEL_TITLE: &str = "Advanced";
const RESET_LABEL: &str = "Reset to defaults";
const CLOSE_LABEL: &str = "Close";
const BACKDROP_ALPHA: u8 = 160;
const PANEL_PADDING_PX: f32 = 22.0;
const HEADER_TO_BODY_GAP_PX: f32 = 12.0;
const BODY_TO_FOOTER_GAP_PX: f32 = 14.0;
const FOOTER_HEIGHT_PX: f32 = 44.0;
const FOOTER_TOP_PADDING_PX: f32 = 10.0;
const GROUP_TOP_GAP_PX: f32 = 18.0;
const GROUP_HEADING_TO_FIELDS_PX: f32 = 8.0;

enum PanelAction {
    None,
    Close,
    Reset,
}

pub fn draw_advanced_panel<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    if !launcher.advanced_panel_open || launcher.updater.changelog_panel_open() {
        return;
    }
    let fields = advanced_fields(launcher);
    if fields.is_empty() {
        launcher.close_advanced_panel();
        return;
    }
    let ctx = ui.ctx().clone();
    let escape_pressed = ctx.input(|input| input.key_pressed(Key::Escape));
    let viewport = ctx.content_rect();
    let panel_rect = panel_rect_in(viewport);
    let mut action = PanelAction::None;

    let backdrop_clicked_outside_panel = Area::new(Id::unique(PANEL_AREA_ID))
        .order(Order::Foreground)
        .fixed_pos(viewport.min)
        .interactable(true)
        .show(&ctx, |ui| {
            let (rect, backdrop_response) = ui.allocate_exact_size(viewport.size(), Sense::click());
            ui.painter().rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(0, 0, 0, BACKDROP_ALPHA),
            );
            ui.scope_builder(UiBuilder::new().max_rect(panel_rect), |ui| {
                let (rect, _) = ui.allocate_exact_size(panel_rect.size(), Sense::click());
                paint_panel_chrome(ui, rect);
                let inner = rect.shrink(PANEL_PADDING_PX);
                let footer_rect = Rect::from_min_max(
                    pos2(inner.left(), inner.bottom() - FOOTER_HEIGHT_PX),
                    inner.right_bottom(),
                );
                let mut body_top = inner.top();
                ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    section_heading(ui, PANEL_TITLE, None);
                    body_top = ui.cursor().top() + HEADER_TO_BODY_GAP_PX;
                });
                let body_bottom = (footer_rect.top() - BODY_TO_FOOTER_GAP_PX).max(body_top);
                let body_rect = Rect::from_min_max(
                    pos2(inner.left(), body_top),
                    pos2(inner.right(), body_bottom),
                );
                ui.scope_builder(UiBuilder::new().max_rect(body_rect), |ui| {
                    ScrollArea::vertical()
                        .id_salt(SCROLL_ID)
                        .auto_shrink([false, false])
                        .show(ui, |ui| draw_grouped_fields(ui, launcher, &fields));
                });
                action = draw_footer(ui, footer_rect);
            });
            backdrop_response.clicked()
                && !backdrop_response
                    .interact_pointer_pos()
                    .is_some_and(|pos| panel_rect.contains(pos))
        })
        .inner;

    if matches!(action, PanelAction::None) && (escape_pressed || backdrop_clicked_outside_panel) {
        action = PanelAction::Close;
    }

    match action {
        PanelAction::None => {}
        PanelAction::Close => launcher.close_advanced_panel(),
        PanelAction::Reset => {
            clear_field_edit_buffers(&ctx, launcher.profile.game_id(), &fields);
            launcher.reset_advanced_settings();
        }
    }
}

fn draw_grouped_fields<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    fields: &[SettingField],
) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let game_id = launcher.profile.game_id();
    let groups = group_fields(fields);
    for (index, (heading, group_fields)) in groups.into_iter().enumerate() {
        if index > 0 {
            ui.add_space(GROUP_TOP_GAP_PX);
        }
        if let Some(title) = heading {
            section_heading(ui, title, None);
            ui.add_space(GROUP_HEADING_TO_FIELDS_PX);
        }
        for field in group_fields {
            let current = launcher.config.setting_value_for(launcher.profile, field);
            if let Some(changed) = draw_field(ui, game_id, field, current) {
                launcher.set_setting(field.id, changed);
            }
        }
    }
}

fn group_fields(fields: &[SettingField]) -> Vec<(Option<&'static str>, Vec<&SettingField>)> {
    let mut groups: Vec<(Option<&'static str>, Vec<&SettingField>)> = Vec::new();
    for field in fields {
        if let Some((_, entries)) = groups.iter_mut().find(|(group, _)| *group == field.group) {
            entries.push(field);
        } else {
            groups.push((field.group, vec![field]));
        }
    }
    groups
}

fn clear_field_edit_buffers(ctx: &eframe::egui::Context, game_id: &str, fields: &[SettingField]) {
    ctx.data_mut(|data| {
        for field in fields {
            data.remove_temp::<String>(Id::unique((FIELD_EDIT_SALT, game_id, field.id)));
        }
    });
}

fn draw_footer(ui: &mut Ui, footer_rect: Rect) -> PanelAction {
    ui.painter().hline(
        footer_rect.x_range(),
        footer_rect.top() + 0.5,
        Stroke::new(1.0, hairline()),
    );
    let content_rect = Rect::from_min_max(
        pos2(
            footer_rect.left(),
            footer_rect.top() + FOOTER_TOP_PADDING_PX,
        ),
        footer_rect.right_bottom(),
    );
    let mut action = PanelAction::None;
    ui.scope_builder(UiBuilder::new().max_rect(content_rect), |ui| {
        ui.horizontal(|ui| {
            if line_button(
                ui,
                RESET_LABEL,
                LineTone::Warm,
                LINE_BUTTON_HEIGHT_PX,
                None,
                true,
            )
            .clicked()
            {
                action = PanelAction::Reset;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if line_button(
                    ui,
                    CLOSE_LABEL,
                    LineTone::Plain,
                    LINE_BUTTON_HEIGHT_PX,
                    None,
                    true,
                )
                .clicked()
                {
                    action = PanelAction::Close;
                }
            });
        });
    });
    action
}

use eframe::egui::{Id, Ui};

use kindred_launcher_core::GameProfile;
use kindred_launcher_core::settings::{
    GAME_DIR_SETTING_ID, SettingField, SettingKind, SettingValue,
};

use crate::launcher::{Launcher, Session};
use crate::palette::ink_muted;
use crate::parts::{
    ControlLook, LINE_BUTTON_HEIGHT_PX, LineTone, OptionNesting, StepDirection, fact_line,
    field_line, line_button, option_line, section_heading, stepper_line,
};
use crate::style::small_font;

const HEADING_TO_FIELDS_PX: f32 = 8.0;
const BUTTON_TOP_GAP_PX: f32 = 14.0;
const BUTTON_LEFT_PX: f32 = 12.0;
const ADVANCED_BUTTON_LABEL: &str = "Advanced";
const FIELD_WIDTH_PX: f32 = 360.0;
pub(super) const FIELD_EDIT_SALT: &str = "settings-field-edit";

pub(super) fn shown_fields<S: Session>(launcher: &Launcher<S>) -> Vec<SettingField> {
    launcher
        .profile
        .settings()
        .into_iter()
        .filter(|field| field.id != GAME_DIR_SETTING_ID && !field.advanced)
        .collect()
}

pub(super) fn advanced_fields<S: Session>(launcher: &Launcher<S>) -> Vec<SettingField> {
    launcher
        .profile
        .settings()
        .into_iter()
        .filter(|field| field.id != GAME_DIR_SETTING_ID && field.advanced)
        .collect()
}

pub(super) fn draw_fields_section<S: Session>(
    ui: &mut Ui,
    launcher: &mut Launcher<S>,
    fields: &[SettingField],
    has_advanced: bool,
) {
    section_heading(ui, "Options", None);
    ui.add_space(HEADING_TO_FIELDS_PX);
    for field in fields {
        let current = launcher.config.setting_value_for(launcher.profile, field);
        if let Some(changed) = draw_field(ui, launcher.profile.game_id(), field, current) {
            launcher.set_setting(field.id, changed);
        }
    }
    if has_advanced {
        if !fields.is_empty() {
            ui.add_space(BUTTON_TOP_GAP_PX);
        }
        ui.horizontal(|ui| {
            ui.add_space(BUTTON_LEFT_PX);
            if line_button(
                ui,
                ADVANCED_BUTTON_LABEL,
                LineTone::Plain,
                LINE_BUTTON_HEIGHT_PX,
                None,
                true,
            )
            .clicked()
            {
                launcher.open_advanced_panel();
            }
        });
    }
}

pub(super) fn draw_field(
    ui: &mut Ui,
    game_id: &str,
    field: &SettingField,
    current: SettingValue,
) -> Option<SettingValue> {
    match (field.kind, current) {
        (SettingKind::Bool, SettingValue::Bool(mut on)) => option_line(
            ui,
            field.label,
            &mut on,
            ControlLook::Editable,
            OptionNesting::Top,
        )
        .changed()
        .then_some(SettingValue::Bool(on)),
        (SettingKind::Choice { options }, SettingValue::Text(text)) => {
            if options.is_empty() {
                return None;
            }
            let at = options
                .iter()
                .position(|option| *option == text)
                .unwrap_or(0);
            let step = stepper_line(
                ui,
                field.label,
                options.get(at).copied().unwrap_or(""),
                true,
            )?;
            let next = match step {
                StepDirection::Forward => (at + 1) % options.len(),
                StepDirection::Back => (at + options.len() - 1) % options.len(),
            };
            Some(SettingValue::Text(options[next].to_owned()))
        }
        (_, SettingValue::Text(text)) => draw_text_field(ui, game_id, field, text),
        (_, SettingValue::Bool(_)) => None,
    }
}

fn draw_text_field(
    ui: &mut Ui,
    game_id: &str,
    field: &SettingField,
    stored: String,
) -> Option<SettingValue> {
    let id = Id::unique((FIELD_EDIT_SALT, game_id, field.id));
    let mut text = ui.data_mut(|data| data.get_temp::<String>(id).unwrap_or(stored));
    let hint = match &field.default {
        SettingValue::Text(default) => default.clone(),
        SettingValue::Bool(_) => String::new(),
    };
    let changed = fact_line(ui, field.label, ink_muted(), |ui| {
        field_line(ui, &mut text, FIELD_WIDTH_PX, &hint, small_font()).changed()
    });
    ui.data_mut(|data| data.insert_temp(id, text.clone()));
    changed.then_some(SettingValue::Text(text))
}

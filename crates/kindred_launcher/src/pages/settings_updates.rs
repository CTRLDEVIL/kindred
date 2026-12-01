use eframe::egui::Ui;

use crate::launcher::Session;
use crate::palette::{ink, ink_muted, not_ready, ready};
use crate::parts::{
    ControlLook, LINE_BUTTON_HEIGHT_PX, LineTone, OptionNesting, UpdateLineState, ValueLettering,
    line_button, option_line, section_heading, update_line, value_line,
};
use crate::style::{body_font, small_font};
use kindred_launcher_core::update::{ChangeKind, WhatsNew};

use crate::launcher::{Launcher, UpdateState};
use crate::platform::{own_build_name, own_channel_label};
use crate::setup::identity;

const HEADING_TO_OPTIONS_PX: f32 = 8.0;
const BUTTONS_TOP_GAP_PX: f32 = 16.0;
const BUTTON_GAP_PX: f32 = 14.0;
const BUTTONS_LEFT_PX: f32 = 12.0;
const STATE_TOP_GAP_PX: f32 = 10.0;
const UPDATE_LINE_INSET_PX: f32 = 12.0;
const UPDATE_LINE_WIDTH_PX: f32 = 384.0;
const WHATS_NEW_TOP_GAP_PX: f32 = 14.0;
const WHATS_NEW_ENTRY_INDENT_PX: f32 = 8.0;
const NO_UPDATE_SOURCE_TEXT: &str = "From git: pull and rebuild";

pub(super) fn draw_updates_section<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    section_heading(ui, "Updates", None);
    ui.add_space(HEADING_TO_OPTIONS_PX);
    let version = format!("{} ({})", env!("CARGO_PKG_VERSION"), own_build_name());
    value_line(
        ui,
        "Launcher",
        &version,
        ValueLettering::Body,
        (ink(), ink()),
    );
    value_line(
        ui,
        "Channel",
        &own_channel_label(),
        ValueLettering::Capitals,
        (ink(), ink()),
    );
    let has_server = launcher.update_url().is_some();
    if !has_server && !identity().has_release_updates() {
        value_line(
            ui,
            "Updates",
            NO_UPDATE_SOURCE_TEXT,
            ValueLettering::Body,
            (ink(), ink()),
        );
        return;
    }
    let server_look = if has_server {
        ControlLook::Editable
    } else {
        ControlLook::Unavailable
    };
    if option_line(
        ui,
        "Check at launch",
        &mut launcher.config.check_for_updates,
        server_look,
        OptionNesting::Top,
    )
    .changed()
    {
        S::apply_settings(launcher);
    }
    #[cfg(feature = "dev-channel")]
    super::settings_dev_channel::draw_dev_channel_options(ui, launcher, has_server);
    ui.add_space(BUTTONS_TOP_GAP_PX);
    draw_update_buttons(ui, launcher);
    draw_update_state(ui, launcher);
    draw_whats_new(ui, launcher);
}

fn draw_whats_new<S: Session>(ui: &mut Ui, launcher: &Launcher<S>) {
    let shown = match &launcher.updater.state {
        UpdateState::Available(update) => Some(WhatsNew::of_update(update)),
        _ => launcher.updater.whats_new.clone(),
    };
    let Some(whats_new) = shown.filter(|whats_new| !whats_new.changes.is_empty()) else {
        return;
    };
    ui.add_space(WHATS_NEW_TOP_GAP_PX);
    ui.horizontal(|ui| {
        ui.add_space(BUTTONS_LEFT_PX);
        ui.label(
            eframe::egui::RichText::new(whats_new.title())
                .font(body_font())
                .color(ink()),
        );
    });
    for kind in ChangeKind::IN_ORDER {
        for entry in whats_new.changes.iter().filter(|entry| entry.kind == kind) {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(BUTTONS_LEFT_PX + WHATS_NEW_ENTRY_INDENT_PX);
                ui.label(
                    eframe::egui::RichText::new(kind.heading())
                        .font(small_font())
                        .color(ink_muted()),
                );
                ui.label(
                    eframe::egui::RichText::new(&entry.text)
                        .font(body_font())
                        .color(ink()),
                );
                if let Some(link) = &entry.link {
                    ui.hyperlink_to("details", link);
                }
            });
        }
    }
}

fn draw_update_buttons<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let ctx = ui.ctx().clone();
    let checking = matches!(
        launcher.updater.state,
        UpdateState::Checking | UpdateState::Updating
    );
    let has_server = launcher.update_url().is_some();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
        ui.add_space(BUTTONS_LEFT_PX);
        if line_button(
            ui,
            "Check for updates",
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            has_server && !checking,
        )
        .clicked()
        {
            launcher.start_update_check(&ctx);
        }
    });
}

fn draw_update_state<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let control = match &launcher.updater.state {
        UpdateState::Available(update) => Some((
            format!("Update ready: {}", update.manifest.build_name()),
            UpdateLineState::Offered,
        )),
        UpdateState::Updating => Some(("Installing…".to_owned(), UpdateLineState::Running)),
        _ => None,
    };
    let plain = match &launcher.updater.state {
        UpdateState::Checking => Some(("Checking…".to_owned(), ink_muted())),
        UpdateState::UpToDate => Some(("Up to date".to_owned(), ready())),
        UpdateState::Updated(short) => Some((format!("Updated to {short}"), ready())),
        UpdateState::Failed(message) => Some((message.clone(), not_ready())),
        _ => None,
    };
    ui.add_space(STATE_TOP_GAP_PX);
    if let Some((text, state)) = control {
        let clicked = ui
            .horizontal(|ui| {
                ui.add_space(BUTTONS_LEFT_PX - UPDATE_LINE_INSET_PX);
                update_line(
                    ui,
                    "settings-updates-update",
                    &text,
                    UPDATE_LINE_WIDTH_PX,
                    state,
                )
                .clicked()
            })
            .inner;
        if clicked {
            let ctx = ui.ctx().clone();
            launcher.start_update_apply(&ctx, false);
        }
        return;
    }
    let Some((text, ink)) = plain else {
        return;
    };
    // The vertical wraps a long failure message inside the page instead of running past its edge.
    ui.horizontal_top(|ui| {
        ui.add_space(BUTTONS_LEFT_PX);
        ui.vertical(|ui| {
            ui.label(
                eframe::egui::RichText::new(text)
                    .font(body_font())
                    .color(ink),
            );
        });
    });
}

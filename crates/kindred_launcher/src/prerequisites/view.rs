use eframe::egui::{Align, Color32, Label, Layout, RichText, Ui};
use kindred_launcher_core::prerequisites::Requirement;

use crate::palette::{ink, ink_muted, not_ready, ready};
use crate::parts::{
    ControlLook, LINE_BUTTON_HEIGHT_PX, LineTone, OptionNesting, line_button, option_line,
    section_heading,
};
use crate::prerequisites::{Entry, ItemStatus, PrerequisiteStep, StepAction};
use crate::style::{body_font, small_font};

const BYTES_PER_MEGABYTE: u64 = 1_000_000;
const ENTRY_GAP_PX: f32 = 10.0;
const HEADING_GAP_PX: f32 = 8.0;
const BUTTONS_TOP_GAP_PX: f32 = 12.0;
const BUTTON_GAP_PX: f32 = 14.0;
const BUTTONS_LEFT_PX: f32 = 12.0;
const TEXT_LEFT_PX: f32 = 12.0;
const SECTION_TITLE: &str = "Extras";
const FETCH_LABEL: &str = "Get";
const CANCEL_LABEL: &str = "Cancel";
const INCLUDE_LABEL: &str = "Include";

pub fn draw_prerequisite_step(ui: &mut Ui, step: &mut PrerequisiteStep) -> StepAction {
    section_heading(ui, SECTION_TITLE, None);
    ui.add_space(HEADING_GAP_PX);
    let busy = step.busy();
    let mut wanted_changes = Vec::new();
    for entry in step.entries() {
        let mut wanted = entry.wanted;
        draw_entry(ui, entry, &mut wanted, busy);
        if wanted != entry.wanted {
            wanted_changes.push((entry.prerequisite.id.clone(), wanted));
        }
        ui.add_space(ENTRY_GAP_PX);
    }
    for (id, wanted) in wanted_changes {
        step.set_wanted(&id, wanted);
    }
    ui.add_space(BUTTONS_TOP_GAP_PX);
    let mut action = StepAction::None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
        ui.add_space(BUTTONS_LEFT_PX);
        let fetch = line_button(
            ui,
            FETCH_LABEL,
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            step.can_fetch(),
        );
        if fetch.clicked() {
            action = StepAction::Fetch;
        }
        let cancel = line_button(
            ui,
            CANCEL_LABEL,
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            busy,
        );
        if cancel.clicked() {
            action = StepAction::Cancel;
        }
    });
    action
}

fn draw_entry(ui: &mut Ui, entry: &Entry, wanted: &mut bool, busy: bool) {
    let (status_text, status_ink) = status_line(entry);
    ui.horizontal(|ui| {
        ui.add_space(TEXT_LEFT_PX);
        ui.label(
            RichText::new(&entry.prerequisite.title)
                .font(body_font())
                .color(ink()),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Label::new(
                RichText::new(status_text)
                    .font(body_font())
                    .color(status_ink),
            ));
        });
    });
    let kind = match entry.prerequisite.requirement {
        Requirement::Required => "Required",
        Requirement::OptIn => "Optional",
    };
    ui.horizontal(|ui| {
        ui.add_space(TEXT_LEFT_PX);
        ui.add(
            Label::new(
                RichText::new(format!("{kind}. {}", entry.prerequisite.licence_notice))
                    .font(small_font())
                    .color(ink_muted()),
            )
            .wrap(),
        );
    });
    if entry.prerequisite.requirement == Requirement::OptIn {
        let look = if busy {
            ControlLook::ReadOnly
        } else {
            ControlLook::Editable
        };
        option_line(ui, INCLUDE_LABEL, wanted, look, OptionNesting::Top);
    }
}

fn status_line(entry: &Entry) -> (String, Color32) {
    match &entry.status {
        ItemStatus::Missing => ("Missing".to_owned(), not_ready()),
        ItemStatus::Verified => ("Verified".to_owned(), ready()),
        ItemStatus::Failed(_) => ("Failed".to_owned(), not_ready()),
        ItemStatus::Downloading { done, total } => (progress_text(*done, *total), ink()),
    }
}

fn progress_text(done: u64, total: Option<u64>) -> String {
    match total.filter(|total| *total > 0) {
        Some(total) => format!("{} %", (done.min(total) * 100) / total),
        None => format!("{} MB", done / BYTES_PER_MEGABYTE),
    }
}

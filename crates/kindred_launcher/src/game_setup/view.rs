use eframe::egui::{Align, Label, Layout, RichText, Sense, Ui, vec2};
use kindred_launcher_core::GameProfile;

use kindred_launcher_core::setup::LogLevel;

use crate::game_setup::{
    CANCEL_LABEL, RESUME_LABEL, RETRY_LABEL, SET_UP_AND_PLAY_LABEL, SKIP_SETUP_LABEL, SetupPhase,
    StepRow, StepState, draw_game_search, paint_state_mark,
};
use crate::launcher::{Launcher, Session};
use crate::pages::game_title_job;
use crate::palette::{ink, ink_muted, not_ready, ready};
use crate::parts::{
    ControlLook, command_button, field_line, meter_line, section_heading, text_control,
};
use crate::style::{body_font, small_font};
use crate::theme::theme;

const SECTION_TITLE: &str = "Set up";
const DONE_WORD: &str = "Done";
const RUNNING_WORD: &str = "Running";
const WAITING_WORD: &str = "Waiting";
const FAILED_WORD: &str = "Failed";
const FOLDER_HINT: &str = "Game folder";
const FOLDER_FIELD_WIDTH_PX: f32 = 360.0;
const HEADING_GAP_PX: f32 = 8.0;
const ROW_GAP_PX: f32 = 10.0;
const BLOCK_GAP_PX: f32 = 14.0;
const TEXT_LEFT_PX: f32 = 12.0;
const COMMAND_SIZE_PX: (f32, f32) = (260.0, 52.0);
const METER_CELLS: u32 = 20;
const METER_PERCENT_MAX: u16 = 100;
const ERROR_MAX_CHARS: usize = 90;
const REPAINT_MILLISECONDS: u64 = 100;
const MARK_COLUMN_PX: f32 = 18.0;
const MARK_ROW_HEIGHT_PX: f32 = 18.0;
const DETAIL_GAP_PX: f32 = 2.0;
const LOG_LINE_MAX_CHARS: usize = 56;
const STEP_WORD: &str = "Step";
const OF_WORD: &str = "of";
const SETUP_TITLE_SIZE_PX: f32 = 34.0;
const TITLE_TO_STATUS_PX: f32 = 6.0;
const HEADER_TO_STEPS_PX: f32 = 22.0;
const STEPS_COLUMN_SHARE: f32 = 0.56;
const COLUMN_GAP_PX: f32 = 40.0;
const ACTIVITY_TITLE: &str = "Activity";
const SETUP_NEEDED_STATUS: &str = "Setup needed";
const SETUP_RUNNING_STATUS: &str = "Setting up";

#[derive(Clone, Copy, PartialEq, Eq)]
enum PageAction {
    None,
    Start,
    Skip,
    Cancel,
}

pub fn draw_setup_page<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    let position = launcher
        .game_setup
        .step_position()
        .map(|(index, count)| format!("{STEP_WORD} {index} {OF_WORD} {count}"));
    draw_header(ui, launcher, position.as_deref());
    ui.add_space(HEADER_TO_STEPS_PX);
    let shows_activity = launcher.game_setup.running()
        || (launcher.game_setup.phase() == SetupPhase::Failed
            && !launcher.game_setup.recent_log().is_empty());
    let total = ui.available_width();
    let steps_width = if shows_activity {
        (total - COLUMN_GAP_PX) * STEPS_COLUMN_SHARE
    } else {
        total
    };
    let mut action = PageAction::None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(
            vec2(steps_width, ui.available_height()),
            Layout::top_down(Align::Min),
            |ui| action = draw_steps_column(ui, launcher),
        );
        if shows_activity {
            ui.add_space(COLUMN_GAP_PX);
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), ui.available_height()),
                Layout::top_down(Align::Min),
                |ui| draw_activity_column(ui, launcher),
            );
        }
    });
    match action {
        PageAction::Start => launcher.start_setup(),
        PageAction::Skip => launcher.skip_setup(),
        PageAction::Cancel => launcher.cancel_setup(),
        PageAction::None => {}
    }
}

fn draw_header<S: Session>(ui: &mut Ui, launcher: &Launcher<S>, position: Option<&str>) {
    let face = theme().look_of(launcher.profile.game_id()).title_face;
    let job = game_title_job(
        launcher.profile.display_name(),
        face,
        SETUP_TITLE_SIZE_PX,
        SETUP_TITLE_SIZE_PX,
        ink(),
        theme().title_extra_letter_spacing_px,
    );
    ui.label(job);
    ui.add_space(TITLE_TO_STATUS_PX);
    let status = if launcher.game_setup.running() {
        SETUP_RUNNING_STATUS
    } else {
        SETUP_NEEDED_STATUS
    };
    let line = match position {
        Some(position) => format!("{status}  /  {position}"),
        None => status.to_owned(),
    };
    ui.label(RichText::new(line).font(body_font()).color(ink_muted()));
}

fn draw_steps_column<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) -> PageAction {
    section_heading(ui, SECTION_TITLE, None);
    ui.add_space(HEADING_GAP_PX);
    let mut action = PageAction::None;
    let rows: Vec<StepRow> = launcher.game_setup.rows().to_vec();
    for row in &rows {
        if draw_row(ui, row) {
            action = PageAction::Start;
        }
        ui.add_space(ROW_GAP_PX);
    }
    if launcher.game_setup.running() {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(REPAINT_MILLISECONDS));
        let mut percent = launcher.game_setup.percent();
        meter_line(
            ui,
            &launcher.game_setup.stage_label(),
            &mut percent,
            METER_PERCENT_MAX,
            METER_CELLS,
            ControlLook::ReadOnly,
        );
        draw_progress_detail(ui, launcher);
        ui.add_space(BLOCK_GAP_PX);
    }
    if launcher.setup_needs_folder() {
        draw_folder(ui, launcher);
    }
    let pressed = draw_command(ui, launcher);
    if pressed != PageAction::None {
        action = pressed;
    }
    if launcher.profile.allow_skip_setup() && !launcher.game_setup.running() {
        ui.add_space(ROW_GAP_PX);
        let skipped = ui
            .horizontal(|ui| {
                ui.add_space(TEXT_LEFT_PX);
                text_control(ui, SKIP_SETUP_LABEL, launcher.setup_can_skip()).clicked()
            })
            .inner;
        if skipped {
            action = PageAction::Skip;
        }
    }
    action
}

fn draw_activity_column<S: Session>(ui: &mut Ui, launcher: &Launcher<S>) {
    section_heading(ui, ACTIVITY_TITLE, None);
    draw_log(ui, launcher);
}

fn draw_row(ui: &mut Ui, row: &StepRow) -> bool {
    let (word, word_ink) = match &row.state {
        StepState::Done => (DONE_WORD, ready()),
        StepState::Running => (RUNNING_WORD, ink()),
        StepState::Waiting => (WAITING_WORD, ink_muted()),
        StepState::Failed(_) => (FAILED_WORD, not_ready()),
    };
    ui.horizontal(|ui| {
        ui.add_space(TEXT_LEFT_PX);
        let (mark, _) =
            ui.allocate_exact_size(vec2(MARK_COLUMN_PX, MARK_ROW_HEIGHT_PX), Sense::hover());
        paint_state_mark(ui.painter(), mark.center(), &row.state);
        ui.label(RichText::new(&row.title).font(body_font()).color(ink()));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(Label::new(
                RichText::new(word).font(body_font()).color(word_ink),
            ));
        });
    });
    let StepState::Failed(message) = &row.state else {
        return false;
    };
    let mut retry = false;
    ui.horizontal(|ui| {
        ui.add_space(TEXT_LEFT_PX);
        ui.label(
            RichText::new(one_short_line(message))
                .font(small_font())
                .color(not_ready()),
        );
        retry = text_control(ui, RETRY_LABEL, true).clicked();
    });
    retry
}

fn draw_progress_detail<S: Session>(ui: &mut Ui, launcher: &Launcher<S>) {
    if let Some(detail) = launcher.game_setup.progress_detail() {
        ui.add_space(DETAIL_GAP_PX);
        ui.horizontal(|ui| {
            ui.add_space(TEXT_LEFT_PX);
            ui.label(RichText::new(detail).font(small_font()).color(ink()));
        });
    }
}

fn draw_log<S: Session>(ui: &mut Ui, launcher: &Launcher<S>) {
    let log = launcher.game_setup.recent_log();
    if log.is_empty() {
        return;
    }
    ui.add_space(ROW_GAP_PX);
    for line in log.lines() {
        let line_ink = match line.level {
            LogLevel::Info => ink_muted(),
            LogLevel::Warn => ink(),
            LogLevel::Error => not_ready(),
        };
        ui.horizontal(|ui| {
            ui.add_space(TEXT_LEFT_PX);
            ui.add(Label::new(
                RichText::new(truncated(&line.text, LOG_LINE_MAX_CHARS))
                    .font(small_font())
                    .color(line_ink),
            ));
        });
    }
}

fn draw_folder<S: Session>(ui: &mut Ui, launcher: &mut Launcher<S>) {
    draw_game_search(ui, launcher, TEXT_LEFT_PX);
    let response = ui
        .horizontal(|ui| {
            ui.add_space(TEXT_LEFT_PX);
            field_line(
                ui,
                &mut launcher.override_text,
                FOLDER_FIELD_WIDTH_PX,
                FOLDER_HINT,
                small_font(),
            )
        })
        .inner;
    if response.lost_focus() && ui.input(|input| input.key_pressed(eframe::egui::Key::Enter)) {
        launcher.apply_override();
    }
    ui.add_space(BLOCK_GAP_PX);
}

fn draw_command<S: Session>(ui: &mut Ui, launcher: &Launcher<S>) -> PageAction {
    let flow = &launcher.game_setup;
    let size = vec2(COMMAND_SIZE_PX.0, COMMAND_SIZE_PX.1);
    ui.horizontal(|ui| {
        ui.add_space(TEXT_LEFT_PX);
        if flow.running() {
            let enabled = !flow.cancel_requested();
            let clicked =
                command_button(ui, CANCEL_LABEL, (size.x, size.y), false, enabled).clicked();
            return if clicked {
                PageAction::Cancel
            } else {
                PageAction::None
            };
        }
        let label = match flow.phase() {
            SetupPhase::Cancelled | SetupPhase::Failed => RESUME_LABEL,
            SetupPhase::Idle | SetupPhase::Running | SetupPhase::Completed => SET_UP_AND_PLAY_LABEL,
        };
        let clicked = command_button(
            ui,
            label,
            (size.x, size.y),
            true,
            launcher.setup_can_start(),
        )
        .clicked();
        if clicked {
            PageAction::Start
        } else {
            PageAction::None
        }
    })
    .inner
}

fn one_short_line(message: &str) -> String {
    truncated(message.lines().next().unwrap_or_default(), ERROR_MAX_CHARS)
}

fn truncated(text: &str, max_chars: usize) -> String {
    if text.chars().count() <= max_chars {
        return text.to_owned();
    }
    let kept: String = text.chars().take(max_chars).collect();
    format!("{kept}…")
}

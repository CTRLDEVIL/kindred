use eframe::egui::{
    Align, Color32, Label, Layout, Rect, RichText, ScrollArea, Sense, Stroke, Ui, UiBuilder, pos2,
    vec2,
};
use kindred_launcher_core::download::FileState;

use crate::downloads::{DownloadList, FileRow, ListAction};
use crate::game_setup::{format_bytes, format_eta, format_rate};
use crate::palette::{hairline, ink, ink_muted, not_ready, ready};
use crate::parts::{LINE_BUTTON_HEIGHT_PX, LineTone, line_button, meter_width, paint_meter_cells};
use crate::style::{body_font, small_font};

const BYTES_UNIT: &str = "bytes";
const METER_CELLS: u32 = 16;
const ROW_HEIGHT_PX: f32 = 34.0;
const SIDE_INSET_PX: f32 = 12.0;
const COLUMN_GAP_PX: f32 = 12.0;
const SIZE_COLUMN_PX: f32 = 84.0;
const DONE_COLUMN_PX: f32 = 84.0;
const SPEED_COLUMN_PX: f32 = 96.0;
const ETA_COLUMN_PX: f32 = 96.0;
const STATE_COLUMN_PX: f32 = 110.0;
const BUTTON_GAP_PX: f32 = 14.0;
const COMMANDS_TO_ROWS_GAP_PX: f32 = 14.0;
const FAILURE_LINE_PADDING_PX: f32 = 6.0;
const START_LABEL: &str = "Start";
const RESUME_LABEL: &str = "Resume";
const PAUSE_LABEL: &str = "Pause";
const CANCEL_LABEL: &str = "Cancel";
const RETRY_LABEL: &str = "Retry";
const RELOAD_LABEL: &str = "Try again";
const LOADING_TEXT: &str = "Loading the download list...";
const TOTAL_NAME: &str = "Total";

struct RowText {
    name: String,
    size: String,
    done: String,
    speed: String,
    eta: String,
    state: String,
    state_ink: Color32,
    filled: u32,
    fill: Color32,
}

pub fn draw_downloads(ui: &mut Ui, list: &DownloadList, can_start: bool) -> ListAction {
    let mut action = ListAction::None;
    if let Some(error) = list.load_error() {
        ui.label(
            RichText::new(&error.player)
                .font(body_font())
                .color(not_ready()),
        );
        if line_button(
            ui,
            RELOAD_LABEL,
            LineTone::Plain,
            LINE_BUTTON_HEIGHT_PX,
            None,
            true,
        )
        .clicked()
        {
            action = ListAction::Reload;
        }
        return action;
    }
    if list.loading() || !list.is_loaded() {
        ui.label(RichText::new(LOADING_TEXT).font(body_font()).color(ink()));
        return action;
    }
    draw_commands(ui, list, can_start, &mut action);
    ui.add_space(COMMANDS_TO_ROWS_GAP_PX);
    draw_row(ui, &total_text(list));
    ScrollArea::vertical()
        .id_salt("download-rows")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            for (index, row) in list.rows().iter().enumerate() {
                draw_row(ui, &row_text(row));
                if let FileState::Failed(error) = &row.state {
                    draw_failure(
                        ui,
                        index,
                        &error.player,
                        can_start && !list.running(),
                        &mut action,
                    );
                }
            }
        });
    action
}

fn draw_commands(ui: &mut Ui, list: &DownloadList, can_start: bool, action: &mut ListAction) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
        ui.add_space(SIDE_INSET_PX);
        let running = list.running();
        let start_label = if list.can_resume() {
            RESUME_LABEL
        } else {
            START_LABEL
        };
        let startable = can_start && !running && !list.startable().is_empty();
        let commands = [
            (start_label, startable, ListAction::Start),
            (PAUSE_LABEL, running, ListAction::Pause),
            (
                CANCEL_LABEL,
                running || list.can_resume(),
                ListAction::Cancel,
            ),
        ];
        for (label, enabled, command) in commands {
            if line_button(
                ui,
                label,
                LineTone::Plain,
                LINE_BUTTON_HEIGHT_PX,
                None,
                enabled,
            )
            .clicked()
            {
                *action = command;
            }
        }
    });
}

fn draw_failure(
    ui: &mut Ui,
    index: usize,
    message: &str,
    can_retry: bool,
    action: &mut ListAction,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = BUTTON_GAP_PX;
        ui.add_space(SIDE_INSET_PX);
        ui.add(Label::new(RichText::new(message).font(small_font()).color(not_ready())).wrap());
        if line_button(
            ui,
            RETRY_LABEL,
            LineTone::Warm,
            LINE_BUTTON_HEIGHT_PX,
            None,
            can_retry,
        )
        .clicked()
        {
            *action = ListAction::Retry(index);
        }
    });
    ui.add_space(FAILURE_LINE_PADDING_PX);
}

fn draw_row(ui: &mut Ui, text: &RowText) {
    let (rect, _) =
        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT_PX), Sense::hover());
    let bar_width = meter_width(METER_CELLS);
    let bar = Rect::from_min_size(
        pos2(rect.right() - SIDE_INSET_PX - bar_width, rect.top()),
        vec2(bar_width, rect.height()),
    );
    paint_meter_cells(ui.painter(), bar, METER_CELLS, text.filled, text.fill);
    let mut right = bar.left() - COLUMN_GAP_PX;
    let columns = [
        (STATE_COLUMN_PX, &text.state, text.state_ink),
        (ETA_COLUMN_PX, &text.eta, ink_muted()),
        (SPEED_COLUMN_PX, &text.speed, ink_muted()),
        (DONE_COLUMN_PX, &text.done, ink()),
        (SIZE_COLUMN_PX, &text.size, ink_muted()),
    ];
    for (width, content, color) in columns {
        put_cell(ui, rect, right - width, right, content, color);
        right -= width + COLUMN_GAP_PX;
    }
    put_cell(
        ui,
        rect,
        rect.left() + SIDE_INSET_PX,
        right,
        &text.name,
        ink(),
    );
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, hairline()),
    );
}

fn put_cell(ui: &mut Ui, row: Rect, left: f32, right: f32, content: &str, color: Color32) {
    let cell = Rect::from_min_max(pos2(left, row.top()), pos2(right.max(left), row.bottom()));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(cell)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.add(Label::new(RichText::new(content).font(body_font()).color(color)).truncate());
        },
    );
}

fn row_text(row: &FileRow) -> RowText {
    let downloading = row.state == FileState::Downloading;
    let rate = row.rate.per_second().filter(|_| downloading);
    let eta = row
        .size
        .filter(|_| downloading)
        .and_then(|size| row.rate.eta(row.done, size));
    let (state, state_ink, fill) = match row.state {
        FileState::Waiting => ("Waiting", ink_muted(), ink()),
        FileState::Downloading => ("Downloading", ink(), ink()),
        FileState::Checking => ("Checking", ink(), ink()),
        FileState::Done => ("Done", ready(), ready()),
        FileState::Failed(_) => ("Failed", not_ready(), not_ready()),
        FileState::Paused => ("Paused", ink_muted(), ink()),
        FileState::Cancelled => ("Cancelled", ink_muted(), ink()),
    };
    RowText {
        name: row.name.clone(),
        size: row.size.map(format_bytes).unwrap_or_default(),
        done: format_bytes(row.done),
        speed: rate
            .map(|rate| format_rate(rate, BYTES_UNIT))
            .unwrap_or_default(),
        eta: eta.map(format_eta).unwrap_or_default(),
        state: state.to_owned(),
        state_ink,
        filled: if row.state == FileState::Done {
            METER_CELLS
        } else {
            filled_cells(row.done, row.size)
        },
        fill,
    }
}

fn total_text(list: &DownloadList) -> RowText {
    let totals = list.totals();
    let rate = list.total_rate().per_second().filter(|_| list.running());
    let eta = totals
        .size
        .filter(|_| list.running())
        .and_then(|size| list.total_rate().eta(totals.done, size));
    RowText {
        name: TOTAL_NAME.to_owned(),
        size: totals.size.map(format_bytes).unwrap_or_default(),
        done: format_bytes(totals.done),
        speed: rate
            .map(|rate| format_rate(rate, BYTES_UNIT))
            .unwrap_or_default(),
        eta: eta.map(format_eta).unwrap_or_default(),
        state: format!("{} of {} files", totals.files_done, totals.files),
        state_ink: ink(),
        filled: filled_cells(totals.done, totals.size),
        fill: ink(),
    }
}

fn filled_cells(done: u64, size: Option<u64>) -> u32 {
    match size.filter(|size| *size > 0) {
        Some(size) => (done.min(size) * METER_CELLS as u64 / size) as u32,
        None => 0,
    }
}

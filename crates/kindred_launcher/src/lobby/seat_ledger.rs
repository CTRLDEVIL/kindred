use eframe::egui::{Align, Align2, Color32, Layout, Pos2, Rect, Stroke, Ui, UiBuilder, pos2, vec2};

use crate::palette::{hairline, ink, ink_muted, ink_unavailable};
use crate::parts::{StepDirection, caps_galley, stepper};
use crate::style::body_font;
use crate::theme::controls;

const LEDGER_ROW_HEIGHT_PX: f32 = 32.0;
const LEDGER_SIDE_PADDING_PX: f32 = 14.0;
const LEDGER_ROWS: usize = 3;
const LEDGER_KEYS: [&str; LEDGER_ROWS] = ["Character", "Status", "Ping"];
const LOCAL_PING_TEXT: &str = "Local";
const NOTHING_YET_TEXT: &str = "-";

pub fn ledger_height() -> f32 {
    LEDGER_ROWS as f32 * LEDGER_ROW_HEIGHT_PX * controls().row_height_scale
}

pub enum PingCell {
    Local,
    Millis(u32),
    Unknown,
}

pub struct SeatLedger<'a> {
    pub character: Option<&'a str>,
    pub character_steps: bool,
    pub status: Option<(&'a str, Color32)>,
    pub ping: PingCell,
}

pub fn draw_seat_ledger(ui: &mut Ui, rect: Rect, ledger: &SeatLedger) -> Option<StepDirection> {
    let style = controls();
    let row_height = LEDGER_ROW_HEIGHT_PX * style.row_height_scale;
    let padding = LEDGER_SIDE_PADDING_PX * style.padding_scale;
    let mut stepped = None;
    for (index, key) in LEDGER_KEYS.into_iter().enumerate() {
        let row = Rect::from_min_size(
            pos2(rect.left(), rect.top() + index as f32 * row_height),
            vec2(rect.width(), row_height),
        );
        paint_row_frame(ui, row, index + 1 == LEDGER_ROWS);
        let key_galley = caps_galley(ui.painter(), key, ink_muted());
        ui.painter().galley(
            pos2(
                row.left() + padding,
                row.center().y - key_galley.size().y / 2.0,
            ),
            key_galley,
            ink_muted(),
        );
        let value_right = pos2(row.right() - padding, row.center().y);
        match index {
            0 => stepped = draw_character(ui, row, padding, ledger),
            1 => draw_status(ui, value_right, ledger.status),
            _ => draw_ping(ui, value_right, &ledger.ping),
        }
    }
    stepped
}

fn paint_row_frame(ui: &Ui, row: Rect, last: bool) {
    let stroke = Stroke::new(1.0, hairline());
    ui.painter().hline(row.x_range(), row.top() + 0.5, stroke);
    if last {
        ui.painter()
            .hline(row.x_range(), row.bottom() - 0.5, stroke);
    }
}

fn draw_character(
    ui: &mut Ui,
    row: Rect,
    padding: f32,
    ledger: &SeatLedger,
) -> Option<StepDirection> {
    let Some(label) = ledger.character else {
        paint_plain(
            ui,
            pos2(row.right() - padding, row.center().y),
            NOTHING_YET_TEXT,
            ink_unavailable(),
        );
        return None;
    };
    let slot = Rect::from_min_max(row.min, pos2(row.right() - padding, row.bottom()));
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(slot)
            .layout(Layout::right_to_left(Align::Center)),
        |ui| stepper(ui, label, None, ledger.character_steps),
    )
    .inner
}

fn draw_status(ui: &Ui, right: Pos2, status: Option<(&str, Color32)>) {
    match status {
        Some((text, color)) => paint_caps(ui, right, text, color),
        None => paint_plain(ui, right, NOTHING_YET_TEXT, ink_unavailable()),
    }
}

fn draw_ping(ui: &Ui, right: Pos2, ping: &PingCell) {
    match ping {
        PingCell::Local => paint_caps(ui, right, LOCAL_PING_TEXT, ink_muted()),
        PingCell::Millis(millis) => paint_plain(ui, right, &format!("{millis} ms"), ink()),
        PingCell::Unknown => paint_plain(ui, right, NOTHING_YET_TEXT, ink_unavailable()),
    }
}

fn paint_caps(ui: &Ui, right: Pos2, text: &str, ink: Color32) {
    let galley = caps_galley(ui.painter(), text, ink);
    let at = Align2::RIGHT_CENTER.anchor_size(right, galley.size()).min;
    ui.painter().galley(at, galley, ink);
}

fn paint_plain(ui: &Ui, right: Pos2, text: &str, ink: Color32) {
    ui.painter()
        .text(right, Align2::RIGHT_CENTER, text, body_font(), ink);
}

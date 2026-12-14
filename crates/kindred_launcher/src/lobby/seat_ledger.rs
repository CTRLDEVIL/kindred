use eframe::egui::{
    Align, Align2, Color32, Id, Layout, Pos2, Rect, Shape, Stroke, Ui, UiBuilder, pos2, vec2,
};

use eframe::egui::{FontId, Response, Sense};
use kindred_ui_style::StatusStyle;

use crate::lobby::look_paint::{lobby_style, paint_stamp, spaced_galley, strong_font};
use crate::palette::{hairline, ink, ink_muted, ink_unavailable};
use crate::parts::{StepDirection, caps_galley, stepper};
use crate::style::body_font;
use crate::theme::controls;

const FRAMED_ROW_HEIGHT_PX: f32 = 36.0;
const FRAMED_SIDE_PADDING_PX: f32 = 16.0;
const FRAMED_KEY_SIZE_PX: f32 = 11.0;
const FRAMED_KEY_SPACING_EM: f32 = 0.2;
const FRAMED_VALUE_SIZE_PX: f32 = 15.0;
const FRAMED_VALUE_SPACING_EM: f32 = 0.14;
const FRAMED_STAMP_SIZE_PX: f32 = 16.0;
const FRAMED_CHEVRON_SIZE_PX: (f32, f32) = (6.0, 11.0);
const FRAMED_CHEVRON_GAP_PX: f32 = 20.0;
const FRAMED_CHEVRON_HIT_PX: f32 = 22.0;
const LEDGER_ROW_HEIGHT_PX: f32 = 32.0;
const LEDGER_SIDE_PADDING_PX: f32 = 14.0;
const LEDGER_ROWS: usize = 3;
const LEDGER_KEYS: [&str; LEDGER_ROWS] = ["Character", "Status", "Ping"];
const LOCAL_PING_TEXT: &str = "Local";
const NOTHING_YET_TEXT: &str = "-";

pub enum PingCell {
    Local,
    Millis(u32),
    Unknown,
}

pub struct SeatLedger<'a> {
    pub has_character: bool,
    pub character: Option<&'a str>,
    pub character_steps: bool,
    pub status: Option<(&'a str, Color32)>,
    pub ping: PingCell,
}

pub fn ledger_height(has_character: bool) -> f32 {
    shown_rows(has_character).count() as f32 * ledger_row_height()
}

fn shown_rows(has_character: bool) -> impl Iterator<Item = (usize, &'static str)> {
    LEDGER_KEYS
        .into_iter()
        .enumerate()
        .filter(move |(index, _)| *index > 0 || has_character)
}

fn ledger_row_height() -> f32 {
    if lobby_style().frames_cards() {
        FRAMED_ROW_HEIGHT_PX
    } else {
        LEDGER_ROW_HEIGHT_PX * controls().row_height_scale
    }
}

pub fn draw_seat_ledger(ui: &mut Ui, rect: Rect, ledger: &SeatLedger) -> Option<StepDirection> {
    if lobby_style().frames_cards() {
        return draw_framed_ledger(ui, rect, ledger);
    }
    let style = controls();
    let row_height = ledger_row_height();
    let padding = LEDGER_SIDE_PADDING_PX * style.padding_scale;
    let mut stepped = None;
    let row_count = shown_rows(ledger.has_character).count();
    for (slot, (index, key)) in shown_rows(ledger.has_character).enumerate() {
        let row = Rect::from_min_size(
            pos2(rect.left(), rect.top() + slot as f32 * row_height),
            vec2(rect.width(), row_height),
        );
        paint_row_frame(ui, row, slot + 1 == row_count);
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

fn draw_framed_ledger(ui: &mut Ui, rect: Rect, ledger: &SeatLedger) -> Option<StepDirection> {
    let mut stepped = None;
    for (slot, (index, key)) in shown_rows(ledger.has_character).enumerate() {
        let row = Rect::from_min_size(
            pos2(rect.left(), rect.top() + slot as f32 * FRAMED_ROW_HEIGHT_PX),
            vec2(rect.width(), FRAMED_ROW_HEIGHT_PX),
        );
        ui.painter()
            .hline(row.x_range(), row.top() + 0.5, Stroke::new(1.0, hairline()));
        let key_galley = spaced_galley(
            ui.painter(),
            &key.to_uppercase(),
            FontId::proportional(FRAMED_KEY_SIZE_PX),
            ink_muted(),
            FRAMED_KEY_SPACING_EM,
        );
        ui.painter().galley(
            pos2(
                row.left() + FRAMED_SIDE_PADDING_PX,
                row.center().y - key_galley.size().y / 2.0,
            ),
            key_galley,
            ink_muted(),
        );
        let right = pos2(row.right() - FRAMED_SIDE_PADDING_PX, row.center().y);
        match index {
            0 => stepped = draw_framed_character(ui, row, ledger),
            1 => draw_framed_status(ui, right, ledger.status),
            _ => draw_framed_ping(ui, right, &ledger.ping),
        }
    }
    stepped
}

fn paint_value(ui: &Ui, right_middle: Pos2, text: &str, colour: Color32) -> Rect {
    let galley = spaced_galley(
        ui.painter(),
        &text.to_uppercase(),
        strong_font(FRAMED_VALUE_SIZE_PX),
        colour,
        FRAMED_VALUE_SPACING_EM,
    );
    let at = Align2::RIGHT_CENTER.anchor_size(right_middle, galley.size());
    ui.painter().galley(at.min, galley, colour);
    at
}

fn draw_framed_character(ui: &mut Ui, row: Rect, ledger: &SeatLedger) -> Option<StepDirection> {
    let right = pos2(row.right() - FRAMED_SIDE_PADDING_PX, row.center().y);
    let Some(label) = ledger.character else {
        paint_value(ui, right, NOTHING_YET_TEXT, ink_unavailable());
        return None;
    };
    if !ledger.character_steps {
        paint_value(ui, right, label, ink());
        return None;
    }
    let chevron_right = paint_chevron(ui, row, right.x, false);
    let value_right = pos2(
        right.x - FRAMED_CHEVRON_SIZE_PX.0 - FRAMED_CHEVRON_GAP_PX,
        right.y,
    );
    let value = paint_value(ui, value_right, label, ink());
    let chevron_left = paint_chevron(ui, row, value.left() - FRAMED_CHEVRON_GAP_PX, true);
    if chevron_left.clicked() {
        Some(StepDirection::Back)
    } else if chevron_right.clicked() {
        Some(StepDirection::Forward)
    } else {
        None
    }
}

fn paint_chevron(ui: &Ui, row: Rect, edge_x: f32, points_left: bool) -> Response {
    let (width, height) = FRAMED_CHEVRON_SIZE_PX;
    let shape = Rect::from_min_size(
        pos2(edge_x - width, row.center().y - height / 2.0),
        vec2(width, height),
    );
    let hit = Rect::from_center_size(shape.center(), vec2(FRAMED_CHEVRON_HIT_PX, row.height()));
    let response = ui.interact(
        hit,
        Id::unique(("framed-chevron", points_left)),
        Sense::click(),
    );
    let colour = if response.hovered() {
        ink()
    } else {
        ink_muted()
    };
    let tip = if points_left {
        shape.left()
    } else {
        shape.right()
    };
    let base = if points_left {
        shape.right()
    } else {
        shape.left()
    };
    ui.painter().add(Shape::line(
        vec![
            pos2(base, shape.top()),
            pos2(tip, shape.center().y),
            pos2(base, shape.bottom()),
        ],
        Stroke::new(1.4, colour),
    ));
    response
}

fn draw_framed_status(ui: &Ui, right: Pos2, status: Option<(&str, Color32)>) {
    match status {
        Some((text, colour)) if lobby_style().status == StatusStyle::OutlinedStamp => {
            paint_stamp(ui.painter(), right, text, colour, FRAMED_STAMP_SIZE_PX);
        }
        Some((text, colour)) => {
            paint_value(ui, right, text, colour);
        }
        None => {
            paint_value(ui, right, NOTHING_YET_TEXT, ink_unavailable());
        }
    }
}

fn draw_framed_ping(ui: &Ui, right: Pos2, ping: &PingCell) {
    match ping {
        PingCell::Local => paint_value(ui, right, LOCAL_PING_TEXT, ink_muted()),
        PingCell::Millis(millis) => paint_value(ui, right, &format!("{millis} ms"), ink_muted()),
        PingCell::Unknown => paint_value(ui, right, NOTHING_YET_TEXT, ink_unavailable()),
    };
}

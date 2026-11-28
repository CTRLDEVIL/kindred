use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2};
use kindred_ui_style::LabelMark;

use crate::palette::{band, hairline_strong, hatch_line};
use crate::parts::{paint_hatching, paint_square};
use crate::theme::controls;

pub fn paint_label_mark(painter: &Painter, center: Pos2, side: f32, color: Color32) {
    match controls().label_mark {
        LabelMark::None => {}
        LabelMark::Square => paint_square(painter, center, side, color),
        LabelMark::Diamond => {
            let reach = side * 0.75;
            painter.add(Shape::convex_polygon(
                vec![
                    pos2(center.x, center.y - reach),
                    pos2(center.x + reach, center.y),
                    pos2(center.x, center.y + reach),
                    pos2(center.x - reach, center.y),
                ],
                color,
                Stroke::NONE,
            ));
        }
    }
}

pub fn paint_unavailable_ground(painter: &Painter, rect: Rect) {
    if controls().shows_hatching() {
        paint_hatching(painter, rect, hatch_line());
    }
}

pub fn paint_button_ground(painter: &Painter, rect: Rect, hovered: bool) {
    let style = controls();
    if style.filled_buttons {
        let fill = if hovered { hairline_strong() } else { band() };
        painter.rect_filled(rect, style.corner_radius_px, fill);
    }
}

pub fn paint_button_border(painter: &Painter, rect: Rect, color: Color32) {
    let style = controls();
    painter.rect_stroke(
        rect,
        style.corner_radius_px,
        Stroke::new(style.border_width_px, color),
        StrokeKind::Inside,
    );
}

use eframe::egui::{Painter, Pos2, Stroke, pos2};

use crate::game_setup::StepState;
use crate::palette::{ink, ink_muted, not_ready, ready};
use crate::parts::{paint_open_square, paint_square};

const MARK_HALF_PX: f32 = 5.0;
const MARK_STROKE_PX: f32 = 2.0;
const FAILED_CROSS_SCALE: f32 = 0.8;
const RUNNING_SQUARE_PX: f32 = 8.0;
const WAITING_SQUARE_PX: f32 = 8.0;
const CHECK_ELBOW: (f32, f32) = (-0.35, 0.7);
const CHECK_TIP: (f32, f32) = (0.9, -0.7);
const CHECK_START: (f32, f32) = (-0.9, 0.1);

pub fn paint_state_mark(painter: &Painter, center: Pos2, state: &StepState) {
    match state {
        StepState::Done => {
            let stroke = Stroke::new(MARK_STROKE_PX, ready());
            let at =
                |(x, y): (f32, f32)| pos2(center.x + x * MARK_HALF_PX, center.y + y * MARK_HALF_PX);
            painter.line_segment([at(CHECK_START), at(CHECK_ELBOW)], stroke);
            painter.line_segment([at(CHECK_ELBOW), at(CHECK_TIP)], stroke);
        }
        StepState::Running => paint_square(painter, center, RUNNING_SQUARE_PX, ink()),
        StepState::Waiting => paint_open_square(painter, center, WAITING_SQUARE_PX, ink_muted()),
        StepState::Failed(_) => {
            let stroke = Stroke::new(MARK_STROKE_PX, not_ready());
            let corner = |x: f32, y: f32| {
                pos2(
                    center.x + x * MARK_HALF_PX * FAILED_CROSS_SCALE,
                    center.y + y * MARK_HALF_PX * FAILED_CROSS_SCALE,
                )
            };
            painter.line_segment([corner(-1.0, -1.0), corner(1.0, 1.0)], stroke);
            painter.line_segment([corner(-1.0, 1.0), corner(1.0, -1.0)], stroke);
        }
    }
}

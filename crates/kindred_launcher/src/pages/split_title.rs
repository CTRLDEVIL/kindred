use std::sync::Arc;

use eframe::egui::{FontId, Galley, Painter, Pos2, Shape, Stroke, pos2};
use kindred_ui_style::BarTitleFont;

use crate::palette::{ink, ink_muted};
use crate::parts::spaced_job;
use crate::style::{light_family, serif_family, title_family_or};
use crate::theme::controls;

const DIAMOND_SIDE_PX: f32 = 16.0;
const DIAMOND_GAP_PX: f32 = 14.0;
const DIAMOND_STROKE_PX: f32 = 1.6;

pub struct SplitTitle {
    first: Arc<Galley>,
    second: Arc<Galley>,
}

impl SplitTitle {
    pub fn layout(painter: &Painter, words: (&str, &str)) -> Self {
        let style = controls().bar_title;
        let family = title_family_or(match style.font {
            BarTitleFont::Light => light_family(),
            BarTitleFont::Serif => serif_family(),
        });
        let lay = |text: &str| {
            painter.layout_job(spaced_job(
                &style.title_text(text),
                FontId::new(style.size_px, family.clone()),
                ink(),
                style.spacing_em,
            ))
        };
        Self {
            first: lay(words.0),
            second: lay(words.1),
        }
    }

    pub fn width(&self) -> f32 {
        self.first.size().x + 2.0 * DIAMOND_GAP_PX + DIAMOND_SIDE_PX + self.second.size().x
    }

    pub fn paint(&self, painter: &Painter, left: f32, middle: f32) {
        let first_at = pos2(left, middle - self.first.size().y / 2.0);
        painter.galley(first_at, self.first.clone(), ink());
        let diamond_left = left + self.first.size().x + DIAMOND_GAP_PX;
        paint_diamond(painter, pos2(diamond_left + DIAMOND_SIDE_PX / 2.0, middle));
        let second_left = diamond_left + DIAMOND_SIDE_PX + DIAMOND_GAP_PX;
        let second_at = pos2(second_left, middle - self.second.size().y / 2.0);
        painter.galley(second_at, self.second.clone(), ink());
    }
}

fn paint_diamond(painter: &Painter, centre: Pos2) {
    let reach = DIAMOND_SIDE_PX / 2.0;
    let stroke = Stroke::new(DIAMOND_STROKE_PX, ink_muted());
    painter.add(Shape::closed_line(
        vec![
            pos2(centre.x, centre.y - reach),
            pos2(centre.x + reach, centre.y),
            pos2(centre.x, centre.y + reach),
            pos2(centre.x - reach, centre.y),
        ],
        stroke,
    ));
    painter.add(Shape::line_segment(
        [
            pos2(centre.x, centre.y - reach / 2.0),
            pos2(centre.x, centre.y + reach / 2.0),
        ],
        stroke,
    ));
}

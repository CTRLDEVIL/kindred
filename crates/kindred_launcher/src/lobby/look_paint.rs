use std::sync::Arc;

use eframe::egui::epaint::{Vertex, WHITE_UV};
use eframe::egui::{
    Color32, FontId, Galley, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2,
};
use kindred_ui_style::{CardFrame, LobbyStyle};

use crate::lobby::GlyphStrokes;
use crate::palette::from_shared;
use crate::parts::spaced_job;
use crate::style::{display_family, strong_family};
use crate::theme::theme;

const STAMP_PAD_LEFT_PX: f32 = 14.0;
const STAMP_PAD_RIGHT_PX: f32 = 11.0;
const STAMP_PAD_Y_PX: f32 = 2.0;
const STAMP_BORDER_PX: f32 = 2.0;

pub fn lobby_style() -> &'static LobbyStyle {
    &theme().lobby_style
}

pub fn card_fill() -> Color32 {
    from_shared(lobby_style().card_fill)
}

pub fn accent() -> Color32 {
    from_shared(lobby_style().accent)
}

pub fn display_font(size: f32) -> FontId {
    FontId::new(size, display_family())
}

pub fn strong_font(size: f32) -> FontId {
    FontId::new(size, strong_family())
}

pub fn spaced_galley(
    painter: &Painter,
    text: &str,
    font: FontId,
    colour: Color32,
    spacing_em: f32,
) -> Arc<Galley> {
    painter.layout_job(spaced_job(text, font, colour, spacing_em))
}

pub fn paint_card_body(painter: &Painter, rect: Rect, frame: &CardFrame) {
    let shadow = vec2(frame.shadow_offset_px, frame.shadow_offset_px);
    painter.rect_filled(
        rect.translate(shadow),
        0.0,
        from_shared(frame.shadow_colour),
    );
    painter.rect_filled(rect, 0.0, card_fill());
}

pub fn paint_card_frame(painter: &Painter, rect: Rect, frame: &CardFrame) {
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(frame.width_px, from_shared(frame.colour)),
        StrokeKind::Inside,
    );
}

pub fn paint_glyph(
    painter: &Painter,
    rect: Rect,
    strokes: GlyphStrokes,
    colour: Color32,
    width: f32,
) {
    for line in strokes {
        let points: Vec<Pos2> = line
            .iter()
            .map(|&(x, y)| {
                pos2(
                    rect.left() + x * rect.width(),
                    rect.top() + y * rect.height(),
                )
            })
            .collect();
        painter.add(Shape::line(points, Stroke::new(width, colour)));
    }
}

pub fn paint_vertical_tone(painter: &Painter, rect: Rect, stops: &[(f32, Color32)]) {
    let mut mesh = Mesh::default();
    for &(share, colour) in stops {
        let y = rect.top() + share * rect.height();
        for x in [rect.left(), rect.right()] {
            mesh.vertices.push(Vertex {
                pos: pos2(x, y),
                uv: WHITE_UV,
                color: colour,
            });
        }
    }
    for band in 0..stops.len().saturating_sub(1) {
        let first = (band * 2) as u32;
        mesh.indices
            .extend([first, first + 1, first + 2, first + 1, first + 3, first + 2]);
    }
    painter.add(Shape::mesh(mesh));
}

pub fn paint_stamp(
    painter: &Painter,
    right_middle: Pos2,
    text: &str,
    colour: Color32,
    size: f32,
) -> Rect {
    let galley = spaced_galley(
        painter,
        &text.to_uppercase(),
        display_font(size),
        colour,
        0.2,
    );
    let outer = Rect::from_min_size(
        pos2(
            right_middle.x - galley.size().x - STAMP_PAD_LEFT_PX - STAMP_PAD_RIGHT_PX,
            right_middle.y - galley.size().y / 2.0 - STAMP_PAD_Y_PX,
        ),
        vec2(
            galley.size().x + STAMP_PAD_LEFT_PX + STAMP_PAD_RIGHT_PX,
            galley.size().y + 2.0 * STAMP_PAD_Y_PX,
        ),
    );
    painter.rect_stroke(
        outer,
        0.0,
        Stroke::new(STAMP_BORDER_PX, colour),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(
            outer.left() + STAMP_PAD_LEFT_PX,
            outer.top() + STAMP_PAD_Y_PX,
        ),
        galley,
        colour,
    );
    outer
}

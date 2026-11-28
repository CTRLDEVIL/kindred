use eframe::egui::epaint::Vertex;
use eframe::egui::{
    Color32, ColorImage, Context, Id, Mesh, Painter, Pos2, Rect, TextureHandle, TextureOptions,
    TextureWrapMode, pos2,
};

use crate::palette::ground;

const DITHER_TEXTURE_SIDE_PX: usize = 64;
const DITHER_DEPTH_LEVELS: u32 = 4;
const DITHER_FULL_LEVEL: u32 = 255;
const DITHER_SEED: u32 = 0x9E37_79B9;
const DITHER_TEXTURE_NAME: &str = "fade-cover-dither";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeAxis {
    Horizontal,
    Vertical,
}

/// Lays the ground colour over `rect`, its opacity given at each stop `(coordinate along the axis, alpha)`.
/// A small noise on the opacity breaks the 8-bit steps a slow fade over dark art would otherwise show as bands.
pub fn paint_fade_cover(painter: &Painter, rect: Rect, axis: FadeAxis, stops: &[(f32, f32)]) {
    let texture = dither_texture(painter.ctx());
    let pixels_per_point = painter.ctx().pixels_per_point();
    let uv_of = |point: Pos2| {
        pos2(
            point.x * pixels_per_point / DITHER_TEXTURE_SIDE_PX as f32,
            point.y * pixels_per_point / DITHER_TEXTURE_SIDE_PX as f32,
        )
    };
    let mut mesh = Mesh::with_texture(texture.id());
    for (index, &(at, alpha)) in stops.iter().enumerate() {
        let (first, second) = match axis {
            FadeAxis::Horizontal => (pos2(at, rect.top()), pos2(at, rect.bottom())),
            FadeAxis::Vertical => (pos2(rect.left(), at), pos2(rect.right(), at)),
        };
        let color = ground().gamma_multiply(boosted(alpha));
        for pos in [first, second] {
            mesh.vertices.push(Vertex {
                pos,
                uv: uv_of(pos),
                color,
            });
        }
        if index > 0 {
            let latest = (index * 2) as u32;
            mesh.add_triangle(latest - 2, latest - 1, latest);
            mesh.add_triangle(latest - 1, latest, latest + 1);
        }
    }
    painter.add(mesh);
}

fn boosted(alpha: f32) -> f32 {
    let mean_loss = DITHER_DEPTH_LEVELS as f32 / 2.0 / DITHER_FULL_LEVEL as f32;
    (alpha * (1.0 + mean_loss)).min(1.0)
}

fn dither_texture(ctx: &Context) -> TextureHandle {
    let id = Id::unique(DITHER_TEXTURE_NAME);
    if let Some(texture) = ctx.data(|data| data.get_temp::<TextureHandle>(id)) {
        return texture;
    }
    let mut state = DITHER_SEED;
    let pixels = (0..DITHER_TEXTURE_SIDE_PX * DITHER_TEXTURE_SIDE_PX)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            let level = (DITHER_FULL_LEVEL - state % (DITHER_DEPTH_LEVELS + 1)) as u8;
            Color32::from_rgba_premultiplied(level, level, level, level)
        })
        .collect();
    let image = ColorImage::new([DITHER_TEXTURE_SIDE_PX, DITHER_TEXTURE_SIDE_PX], pixels);
    let options = TextureOptions {
        wrap_mode: TextureWrapMode::Repeat,
        ..TextureOptions::NEAREST
    };
    let texture = ctx.load_texture(DITHER_TEXTURE_NAME, image, options);
    ctx.data_mut(|data| data.insert_temp(id, texture.clone()));
    texture
}

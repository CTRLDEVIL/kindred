use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use eframe::egui::{
    Color32, ColorImage, Context, Id, Mesh, Painter, Rect, TextureHandle, TextureOptions, pos2,
};

use crate::palette::ground;
use crate::parts::blue_noise::blue_noise_at;

const DITHER_ALPHA_SPAN_LEVELS: f32 = 10.0;
const FULL_LEVEL: f32 = 255.0;
const COLOUR_NOISE_OFFSET_PX: (usize, usize) = (32, 21);
const MAX_TEXTURE_SIDE_PX: usize = 8192;
const CACHE_KEEP_PASSES: u64 = 4;
const FADE_TEXTURE_PREFIX: &str = "fade-cover-";
const FULL_UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FadeAxis {
    Horizontal,
    Vertical,
}

#[derive(Clone, Default)]
struct FadeTextures {
    by_key: HashMap<u64, (TextureHandle, u64)>,
}

/// Lays the ground colour over `rect`, its opacity given at each stop `(coordinate along the axis, alpha)`.
/// The opacity is worked out per physical pixel in float and dithered to 8 bits with blue noise, in a
/// texture drawn one to one, so a slow fade over dark art shows no bands.
pub fn paint_fade_cover(painter: &Painter, rect: Rect, axis: FadeAxis, stops: &[(f32, f32)]) {
    let ctx = painter.ctx();
    let pixels_per_point = ctx.pixels_per_point();
    let (left_px, top_px) = (
        (rect.left() * pixels_per_point).round(),
        (rect.top() * pixels_per_point).round(),
    );
    let width_px = ((rect.right() * pixels_per_point).round() - left_px).max(0.0) as usize;
    let height_px = ((rect.bottom() * pixels_per_point).round() - top_px).max(0.0) as usize;
    if width_px == 0
        || height_px == 0
        || width_px > MAX_TEXTURE_SIDE_PX
        || height_px > MAX_TEXTURE_SIDE_PX
        || stops.is_empty()
    {
        return;
    }
    let origin = match axis {
        FadeAxis::Horizontal => rect.left(),
        FadeAxis::Vertical => rect.top(),
    };
    let relative: Vec<(f32, f32)> = stops
        .iter()
        .map(|&(at, alpha)| (at - origin, alpha))
        .collect();
    let key = texture_key(width_px, height_px, axis, pixels_per_point, &relative);
    let texture = cached_texture(ctx, key, || {
        let image = fade_image(width_px, height_px, axis, pixels_per_point, &relative);
        ctx.load_texture(
            format!("{FADE_TEXTURE_PREFIX}{key:x}"),
            image,
            TextureOptions::NEAREST,
        )
    });
    let drawn = Rect::from_min_max(
        pos2(left_px / pixels_per_point, top_px / pixels_per_point),
        pos2(
            (left_px + width_px as f32) / pixels_per_point,
            (top_px + height_px as f32) / pixels_per_point,
        ),
    );
    let mut mesh = Mesh::with_texture(texture.id());
    mesh.add_rect_with_uv(drawn, FULL_UV, Color32::WHITE);
    painter.add(mesh);
}

fn texture_key(
    width_px: usize,
    height_px: usize,
    axis: FadeAxis,
    pixels_per_point: f32,
    stops: &[(f32, f32)],
) -> u64 {
    let mut hasher = DefaultHasher::new();
    (width_px, height_px, axis, pixels_per_point.to_bits()).hash(&mut hasher);
    ground().to_array().hash(&mut hasher);
    for &(at, alpha) in stops {
        (at.to_bits(), alpha.to_bits()).hash(&mut hasher);
    }
    hasher.finish()
}

fn cached_texture(ctx: &Context, key: u64, make: impl FnOnce() -> TextureHandle) -> TextureHandle {
    let pass = ctx.cumulative_pass_nr();
    let store_id = Id::NULL;
    let found = ctx.data_mut(|data| {
        let textures = data.get_temp_mut_or_default::<FadeTextures>(store_id);
        textures.by_key.get_mut(&key).map(|(handle, last_used)| {
            *last_used = pass;
            handle.clone()
        })
    });
    if let Some(handle) = found {
        return handle;
    }
    let handle = make();
    ctx.data_mut(|data| {
        let textures = data.get_temp_mut_or_default::<FadeTextures>(store_id);
        textures
            .by_key
            .retain(|_, (_, last_used)| last_used.saturating_add(CACHE_KEEP_PASSES) >= pass);
        textures.by_key.insert(key, (handle.clone(), pass));
    });
    handle
}

fn alpha_profile(along_px: usize, pixels_per_point: f32, stops: &[(f32, f32)]) -> Vec<f32> {
    let mut next = 0;
    (0..along_px)
        .map(|index| {
            let at = (index as f32 + 0.5) / pixels_per_point;
            while next < stops.len() && stops[next].0 < at {
                next += 1;
            }
            if next == 0 {
                return stops[0].1;
            }
            if next == stops.len() {
                return stops[next - 1].1;
            }
            let ((from_at, from_alpha), (to_at, to_alpha)) = (stops[next - 1], stops[next]);
            let span = to_at - from_at;
            if span <= 0.0 {
                return to_alpha;
            }
            from_alpha + (to_alpha - from_alpha) * (at - from_at) / span
        })
        .collect()
}

fn fade_image(
    width_px: usize,
    height_px: usize,
    axis: FadeAxis,
    pixels_per_point: f32,
    stops: &[(f32, f32)],
) -> ColorImage {
    let along_px = match axis {
        FadeAxis::Horizontal => width_px,
        FadeAxis::Vertical => height_px,
    };
    let profile = alpha_profile(along_px, pixels_per_point, stops);
    let base = ground().to_array().map(f32::from);
    let mut pixels = Vec::with_capacity(width_px * height_px);
    for y in 0..height_px {
        for x in 0..width_px {
            let alpha = match axis {
                FadeAxis::Horizontal => profile[x],
                FadeAxis::Vertical => profile[y],
            }
            .clamp(0.0, 1.0);
            pixels.push(dithered_pixel(x, y, alpha, base));
        }
    }
    ColorImage::new([width_px, height_px], pixels)
}

fn dithered_pixel(x: usize, y: usize, alpha: f32, base: [f32; 4]) -> Color32 {
    if alpha <= 0.0 {
        return Color32::TRANSPARENT;
    }
    let level = if alpha >= 1.0 {
        FULL_LEVEL
    } else {
        (alpha * FULL_LEVEL + blue_noise_at(x, y) * DITHER_ALPHA_SPAN_LEVELS)
            .round()
            .clamp(0.0, FULL_LEVEL)
    };
    let colour_noise = blue_noise_at(x + COLOUR_NOISE_OFFSET_PX.0, y + COLOUR_NOISE_OFFSET_PX.1);
    let channel = |value: f32| {
        (value * level / FULL_LEVEL + 0.5 + colour_noise)
            .floor()
            .clamp(0.0, level) as u8
    };
    Color32::from_rgba_premultiplied(
        channel(base[0]),
        channel(base[1]),
        channel(base[2]),
        level as u8,
    )
}

use std::path::Path;

use imgui::{DrawCmd, DrawCmdParams, DrawData, DrawVert};

pub const FONT_TEXTURE_ID: usize = 1;
const BACKDROP_RGB: [f32; 3] = [52.0, 60.0, 56.0];

pub struct FontTexture {
    pub width: usize,
    pub height: usize,
    pub rgba: Vec<u8>,
}

pub struct Canvas {
    width: usize,
    height: usize,
    rgb: Vec<[f32; 3]>,
}

impl FontTexture {
    pub fn sample(&self, uv: [f32; 2]) -> [f32; 4] {
        let x = (uv[0] * self.width as f32 - 0.5).max(0.0);
        let y = (uv[1] * self.height as f32 - 0.5).max(0.0);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let texel = |tx: usize, ty: usize| {
            let at = (ty.min(self.height - 1) * self.width + tx.min(self.width - 1)) * 4;
            [0, 1, 2, 3].map(|channel| f32::from(self.rgba[at + channel]) / 255.0)
        };
        let (a, b, c, d) = (
            texel(x0, y0),
            texel(x0 + 1, y0),
            texel(x0, y0 + 1),
            texel(x0 + 1, y0 + 1),
        );
        [0, 1, 2, 3].map(|channel| {
            let top = a[channel] + (b[channel] - a[channel]) * fx;
            let bottom = c[channel] + (d[channel] - c[channel]) * fx;
            top + (bottom - top) * fy
        })
    }
}

impl Canvas {
    pub fn new(size: [usize; 2]) -> Self {
        Self {
            width: size[0],
            height: size[1],
            rgb: vec![BACKDROP_RGB; size[0] * size[1]],
        }
    }

    pub fn draw(&mut self, draw_data: &DrawData, font: &FontTexture) {
        for list in draw_data.draw_lists() {
            let vertices = list.vtx_buffer();
            let indices = list.idx_buffer();
            for command in list.commands() {
                let DrawCmd::Elements {
                    count,
                    cmd_params:
                        DrawCmdParams {
                            clip_rect,
                            texture_id,
                            vtx_offset,
                            idx_offset,
                        },
                } = command
                else {
                    continue;
                };
                let textured = texture_id.id() == FONT_TEXTURE_ID;
                for triangle in indices[idx_offset..idx_offset + count].as_chunks::<3>().0 {
                    let corner = |slot: usize| vertices[vtx_offset + usize::from(triangle[slot])];
                    self.fill_triangle(
                        [corner(0), corner(1), corner(2)],
                        clip_rect,
                        textured.then_some(font),
                    );
                }
            }
        }
    }

    fn fill_triangle(
        &mut self,
        corners: [DrawVert; 3],
        clip: [f32; 4],
        font: Option<&FontTexture>,
    ) {
        let [a, mut b, mut c] = corners;
        let mut area = edge(a.pos, b.pos, c.pos);
        if area == 0.0 {
            return;
        }
        if area < 0.0 {
            std::mem::swap(&mut b, &mut c);
            area = -area;
        }
        let xs = [a.pos[0], b.pos[0], c.pos[0]];
        let ys = [a.pos[1], b.pos[1], c.pos[1]];
        let left = xs
            .iter()
            .copied()
            .fold(f32::MAX, f32::min)
            .max(clip[0])
            .max(0.0);
        let right = xs
            .iter()
            .copied()
            .fold(f32::MIN, f32::max)
            .min(clip[2])
            .min(self.width as f32);
        let top = ys
            .iter()
            .copied()
            .fold(f32::MAX, f32::min)
            .max(clip[1])
            .max(0.0);
        let bottom = ys
            .iter()
            .copied()
            .fold(f32::MIN, f32::max)
            .min(clip[3])
            .min(self.height as f32);
        if left >= right || top >= bottom {
            return;
        }
        for py in top.floor() as usize..bottom.ceil() as usize {
            for px in left.floor() as usize..right.ceil() as usize {
                let point = [px as f32 + 0.5, py as f32 + 0.5];
                if point[0] < clip[0]
                    || point[0] >= clip[2]
                    || point[1] < clip[1]
                    || point[1] >= clip[3]
                {
                    continue;
                }
                let weights = [
                    edge(b.pos, c.pos, point),
                    edge(c.pos, a.pos, point),
                    edge(a.pos, b.pos, point),
                ];
                let edges = [(b.pos, c.pos), (c.pos, a.pos), (a.pos, b.pos)];
                let inside = weights.iter().zip(edges).all(|(weight, (from, to))| {
                    *weight > 0.0 || (*weight == 0.0 && owns_edge(from, to))
                });
                if !inside {
                    continue;
                }
                let [wa, wb, wc] = weights.map(|weight| weight / area);
                let mix = |pick: fn(&DrawVert, usize) -> f32, channel: usize| {
                    pick(&a, channel) * wa + pick(&b, channel) * wb + pick(&c, channel) * wc
                };
                let mut color =
                    [0, 1, 2, 3].map(|channel| mix(|v, i| f32::from(v.col[i]) / 255.0, channel));
                if let Some(font) = font {
                    let texel = font.sample([mix(|v, i| v.uv[i], 0), mix(|v, i| v.uv[i], 1)]);
                    color = [0, 1, 2, 3].map(|channel| color[channel] * texel[channel]);
                }
                let pixel = &mut self.rgb[py * self.width + px];
                for channel in 0..3 {
                    pixel[channel] =
                        color[channel] * 255.0 * color[3] + pixel[channel] * (1.0 - color[3]);
                }
            }
        }
    }

    pub fn save(&self, folder_name: &str, name: &str) {
        let mut image = image::RgbImage::new(self.width as u32, self.height as u32);
        for (index, pixel) in self.rgb.iter().enumerate() {
            let at = (index % self.width) as u32;
            let row = (index / self.width) as u32;
            image.put_pixel(
                at,
                row,
                image::Rgb(pixel.map(|channel| channel.round().clamp(0.0, 255.0) as u8)),
            );
        }
        let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .join(folder_name);
        std::fs::create_dir_all(&folder).expect("snapshot folder");
        image
            .save(folder.join(format!("{name}.png")))
            .expect("png written");
    }
}

fn edge(from: [f32; 2], to: [f32; 2], point: [f32; 2]) -> f32 {
    (to[0] - from[0]) * (point[1] - from[1]) - (to[1] - from[1]) * (point[0] - from[0])
}

fn owns_edge(from: [f32; 2], to: [f32; 2]) -> bool {
    let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
    dy > 0.0 || (dy == 0.0 && dx < 0.0)
}

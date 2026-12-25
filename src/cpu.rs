use egui::*;
use std::collections::HashMap;
#[derive(Default)]
pub struct Painter(HashMap<TextureId, ColorImage>);
fn pack(r: u8, g: u8, b: u8) -> u32 {
    u32::from_be_bytes([0, r, g, b])
}
impl Painter {
    pub fn paint(
        &mut self,
        ctx: &Context,
        out: FullOutput,
        width: u32,
        height: u32,
        pixels: &mut [u32],
    ) {
        let map = &mut self.0;
        pixels.fill(0);
        for (k, d) in out.textures_delta.set {
            let im = match d.image {
                ImageData::Color(im) => (*im).clone(),
                ImageData::Font(im) => ColorImage {
                    size: im.size,
                    pixels: im.srgba_pixels(None).collect(),
                },
            };
            if let Some([x, y]) = d.pos {
                let base = map.get_mut(&k).unwrap();
                for j in 0..im.height() {
                    for h in 0..im.width() {
                        base[(x + h, y + j)] = im[(h, j)]
                    }
                }
            } else {
                map.insert(k, im);
            }
        }
        let scale = out.pixels_per_point;
        for cl in ctx.tessellate(out.shapes, scale) {
            let epaint::Primitive::Mesh(mesh) = cl.primitive else {
                continue;
            };
            let tex = &map[&mesh.texture_id];
            for is in mesh.indices.chunks_exact(3) {
                let [a, b, c] = [0, 1, 2].map(|j| {
                    let mut v = mesh.vertices[is[j] as usize];
                    v.pos = v.pos * scale;
                    v
                });
                let r = Rect::from_points(&[a.pos, b.pos, c.pos])
                    .intersect(Rect::from_min_max(
                        cl.clip_rect.min * scale,
                        cl.clip_rect.max * scale,
                    ))
                    .intersect(Rect::from_min_size(
                        Pos2::ZERO,
                        vec2(width as f32, height as f32),
                    ));
                let cross = |v: Vec2, w: Vec2| v.x * w.y - v.y * w.x;
                let (v, w) = (b.pos - a.pos, c.pos - a.pos);
                let det = cross(v, w);
                if det == 0. {
                    continue;
                }
                let flat = a.color == b.color
                    && b.color == c.color
                    && a.color.a() == 255
                    && [a.uv, b.uv, c.uv] == [epaint::WHITE_UV; 3];
                let solid = pack(a.color.r(), a.color.g(), a.color.b());
                for y in r.top() as u32..r.bottom().ceil() as u32 {
                    for x in r.left() as u32..r.right().ceil() as u32 {
                        let d = pos2(x as f32 + 0.5, y as f32 + 0.5) - a.pos;
                        let l = cross(d, w) / det;
                        let h = cross(v, d) / det;
                        let k = 1. - l - h;
                        if l.min(h).min(k) < -0.00001 {
                            continue;
                        }
                        let dst = &mut pixels[(y * width + x) as usize];
                        if flat {
                            *dst = solid;
                            continue;
                        }
                        let uv = a.uv + (b.uv - a.uv) * l + (c.uv - a.uv) * h;
                        let t = tex[(
                            ((uv.x * tex.width() as f32) as usize).min(tex.width() - 1),
                            ((uv.y * tex.height() as f32) as usize).min(tex.height() - 1),
                        )];
                        let color = |j: usize| {
                            (a.color[j] as f32 * k + b.color[j] as f32 * l + c.color[j] as f32 * h)
                                * t[j] as f32
                                / 255.
                        };
                        let remain = 1. - color(3) / 255.;
                        let channel = |j, shift: u32| {
                            (color(j) + ((*dst >> shift) & 255) as f32 * remain) as u8
                        };
                        *dst = pack(channel(0, 16), channel(1, 8), channel(2, 0));
                    }
                }
            }
        }
        for k in out.textures_delta.free {
            map.remove(&k);
        }
    }
}

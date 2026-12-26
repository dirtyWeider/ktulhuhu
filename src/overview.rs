use super::*;

fn count_label(n: usize) -> String {
    let noun = match (n % 100, n % 10) {
        (11..=14, _) => "заметок",
        (_, 1) => "заметка",
        (_, 2..=4) => "заметки",
        _ => "заметок",
    };
    format!("{n} {noun}")
}

#[derive(Default)]
pub struct Overview {
    pub count: usize,
    pub deselected: bool,
    mask: Option<image::GrayImage>,
    art: Option<TextureHandle>,
}
impl Overview {
    pub fn show(&mut self, u: &Ui, p: Palette) {
        let area = u.max_rect().expand(10.).intersect(u.ctx().screen_rect());
        if !area.is_positive() {
            return;
        }
        let mask = self.mask.get_or_insert_with(|| {
            image::load_from_memory(include_bytes!("../assets/reading.png"))
                .unwrap()
                .into_luma8()
        });
        let aspect = mask.width() as f32 / mask.height() as f32;
        // Keep the island proportional even on narrow panels and ultrawide displays.
        let scene_height = area.height().min(area.width() * 1.55);
        let width = (scene_height * aspect).max(area.width());
        let middle = scene_height * aspect * 0.42;
        let scale = (u.ctx().pixels_per_point() * scene_height / mask.height() as f32).min(1.);
        let size = [
            (mask.width() as f32 * scale).round().max(1.) as usize,
            (mask.height() as f32 * scale).round().max(1.) as usize,
        ];
        if self.art.as_ref().is_none_or(|t| t.size() != size) {
            let reduced = image::imageops::thumbnail(mask, size[0] as u32, size[1] as u32);
            let pixels = reduced
                .into_raw()
                .into_iter()
                .map(|value| Color32::from_white_alpha(255 - value))
                .collect();
            self.art = Some(u.ctx().load_texture(
                "reading",
                ColorImage { size, pixels },
                TextureOptions::LINEAR,
            ));
        }
        let painter = u.ctx().layer_painter(u.layer_id()).with_clip_rect(area);
        let art = self.art.as_ref().unwrap();
        let tone = mix(p.bg, mix(p.fg, p.ac, 76), 78);
        let x = area.center().x;
        let edges = [
            (x - width / 2., 0.),
            (x - middle / 2., 0.29),
            (x + middle / 2., 0.71),
            (x + width / 2., 1.),
        ];
        let y = area.center().y;
        let bands = [
            (area.top(), 0.),
            (y - scene_height * 0.18, 0.32),
            (y + scene_height * 0.22, 0.72),
            (area.bottom(), 1.),
        ];
        for pair in edges.windows(2) {
            let [(a, l), (b, r)] = [pair[0], pair[1]];
            for band in bands.windows(2) {
                let [(top, t), (bottom, v)] = [band[0], band[1]];
                painter.image(
                    art.id(),
                    Rect::from_min_max(pos2(a, top), pos2(b, bottom)),
                    Rect::from_min_max(pos2(l, t), pos2(r, v)),
                    tone,
                );
            }
        }
        painter.text(
            pos2(x, egui::lerp(bands[2].0..=area.bottom(), 0.61)),
            Align2::CENTER_CENTER,
            count_label(self.count),
            FontId::proportional((area.height() * 0.029).clamp(16., 26.)),
            mix(p.fg, p.ac, 22),
        );
    }
}

#[test]
fn plural_forms() {
    for (n, t) in [
        (0, "заметок"),
        (1, "заметка"),
        (4, "заметки"),
        (11, "заметок"),
        (14, "заметок"),
        (21, "заметка"),
        (102, "заметки"),
        (113, "заметок"),
    ] {
        assert_eq!(count_label(n), format!("{n} {t}"));
    }
}

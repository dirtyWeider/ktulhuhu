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

// Keep a fine, antialiased line at fractional DPI and limit weight on UHD.
fn stroke_width(ppp: f32) -> f32 {
    (0.85 * ppp).clamp(0.95, 1.6) / ppp
}

fn map_axis(stops: &[(f32, f32); 4], position: f32) -> f32 {
    let i = if position < stops[1].1 {
        0
    } else if position < stops[2].1 {
        1
    } else {
        2
    };
    let (a, t) = stops[i];
    let (b, u) = stops[i + 1];
    egui::lerp(a..=b, (position - t) / (u - t))
}

#[derive(Default)]
pub struct Overview {
    pub count: usize,
    pub deselected: bool,
}
impl Overview {
    pub fn show(&mut self, u: &Ui, p: Palette) {
        let area = u.max_rect().expand(10.).intersect(u.ctx().screen_rect());
        if !area.is_positive() {
            return;
        }
        let aspect = 1.5;
        // Keep the island proportional even on narrow panels and ultrawide displays.
        let scene_height = area.height().min(area.width() * 1.55);
        let width = (scene_height * aspect).max(area.width());
        let middle = scene_height * aspect * 0.42;
        let painter = u.ctx().layer_painter(u.layer_id()).with_clip_rect(area);
        let tone = mix(p.bg, mix(p.fg, p.ac, 76), 58);
        let stroke = Stroke::new(stroke_width(u.ctx().pixels_per_point()), tone);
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
        // Map centerlines into the responsive scene before stroking them. Only
        // positions scale with the window, never the weight of the strokes.
        let mut path = Vec::new();
        for pair in include_bytes!("../assets/reading.lines").chunks_exact(4) {
            if pair == [255; 4] {
                if path.len() > 1 {
                    painter.add(Shape::line(std::mem::take(&mut path), stroke));
                } else {
                    path.clear()
                }
                continue;
            }
            let point = |i: usize| u16::from_le_bytes([pair[i], pair[i + 1]]) as f32 / 65534.;
            path.push(pos2(map_axis(&edges, point(0)), map_axis(&bands, point(2))));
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

#[test]
fn scene_strokes_do_not_grow_with_window() {
    for scale in [1., 1.25, 1.5, 2., 2.5, 3.] {
        assert!((0.94..=1.61).contains(&(stroke_width(scale) * scale)));
    }
    let bytes = include_bytes!("../assets/reading.lines");
    assert_eq!(bytes.len() % 4, 0);
    let mut points = 0;
    for pair in bytes.chunks_exact(4) {
        if pair == [255; 4] {
            assert!(points >= 2);
            points = 0;
        } else {
            points += 1
        }
    }
    assert_eq!(points, 0);
}

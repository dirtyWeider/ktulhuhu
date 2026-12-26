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
    art: Option<TextureHandle>,
}
impl Overview {
    pub fn show(&mut self, u: &Ui, p: Palette) {
        let art = self.art.get_or_insert_with(|| {
            let mask = image::load_from_memory(include_bytes!("../assets/reading.png"))
                .unwrap()
                .into_luma8();
            let size = [mask.width() as usize, mask.height() as usize];
            let pixels = mask
                .into_raw()
                .into_iter()
                .map(|value| Color32::from_white_alpha(255 - value))
                .collect();
            u.ctx().load_texture(
                "reading",
                ColorImage { size, pixels },
                TextureOptions::LINEAR,
            )
        });
        let area = u.available_rect_before_wrap();
        let width = (area.width() * 0.55).min(area.height() * 0.42).min(225.);
        let size = art.size_vec2() * (width / art.size_vec2().x);
        let rect = Rect::from_center_size(area.center() - vec2(0., 21.), size);
        let tone = mix(p.bg, mix(p.fg, p.ac, 78), 63);
        u.painter().image(
            art.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            tone,
        );
        u.painter().text(
            rect.center_bottom() + vec2(0., 31.),
            Align2::CENTER_CENTER,
            count_label(self.count),
            bold(17.),
            p.dim,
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

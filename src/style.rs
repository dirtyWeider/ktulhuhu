use egui::*;
use egui_phosphor as ph;
pub const THEMES: [(&str, u32, u32, u32, u32); 16] = [
    ("Коралл", 0xf4f3f2, 0xffffff, 0x28272a, 0xd94743),
    ("Папирус", 0xece3d0, 0xfff9ea, 0x443626, 0xae512a),
    ("Матча", 0xe0ebe2, 0xf6fcf6, 0x1d3b31, 0x147659),
    ("Сирень", 0xece6f6, 0xfbf9ff, 0x332947, 0x8150c0),
    ("Сакура", 0xf8e4e9, 0xfff9fa, 0x482832, 0xb93768),
    ("Лагуна", 0xdcecf2, 0xf8fcff, 0x193442, 0x087d99),
    ("Графит", 0xe6e7ea, 0xffffff, 0x202126, 0x485267),
    ("Мёд", 0xffedc9, 0xfffcf5, 0x48351b, 0x995000),
    ("Глубина", 0x13181f, 0x1c232d, 0xe8ecf1, 0x68d5bf),
    ("Полночь", 0x090e14, 0x121d2b, 0xeaf0f3, 0x5bc4dc),
    ("Магма", 0x171719, 0x222225, 0xf5f2ee, 0xff7566),
    ("Тайга", 0x0d201e, 0x142d28, 0xe2f3e7, 0x8bdeb0),
    ("Пульсар", 0x24192f, 0x322341, 0xf4eaff, 0xe2a8ff),
    ("Мокко", 0x221b19, 0x302724, 0xf6e9dc, 0xf6bb83),
    ("Бордо", 0x26171e, 0x38222b, 0xffedf5, 0xff90b4),
    ("Затмение", 0x070809, 0x101113, 0xf1f1f1, 0xffcf64),
];
pub fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub fn mix(a: Color32, b: Color32, p: u32) -> Color32 {
    let f = |x: u8, y: u8| ((x as u32 * (100 - p) + y as u32 * p) / 100) as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub side: Color32,
    pub bg: Color32,
    pub fg: Color32,
    pub ac: Color32,
    pub dim: Color32,
    pub line: Color32,
    pub sel: Color32,
}
pub fn palette(ctx: &Context, i: usize) -> Palette {
    let (_, s, b, f, a) = THEMES[i];
    let (side, bg, fg, ac) = (rgb(s), rgb(b), rgb(f), rgb(a));
    let line = mix(bg, fg, 12);
    let sel = mix(bg, ac, 14);
    let mut v = if i < 8 {
        Visuals::light()
    } else {
        Visuals::dark()
    };
    v.override_text_color = Some(fg);
    v.panel_fill = bg;
    v.window_fill = bg;
    v.extreme_bg_color = side;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1., line);
    v.widgets.hovered.weak_bg_fill = sel;
    v.widgets.inactive.weak_bg_fill = side;
    v.selection.bg_fill = mix(bg, ac, 32);
    v.widgets.inactive.bg_fill = mix(bg, fg, 10);
    v.widgets.inactive.fg_stroke = Stroke::new(1., fg);
    v.window_stroke = Stroke::new(1., line);
    v.selection.stroke = Stroke::new(1., ac);
    ctx.set_visuals(v);
    Palette {
        side,
        bg,
        fg,
        ac,
        dim: mix(bg, fg, 63),
        line,
        sel,
    }
}
pub fn fonts(c: &Context) {
    let mut f = FontDefinitions::default();
    let prop = FontFamily::Proportional;
    for (name, data) in [
        (
            "ui",
            include_bytes!("../assets/OpenSans-Regular.ttf").as_slice(),
        ),
        (
            "bold",
            include_bytes!("../assets/OpenSans-Bold.ttf").as_slice(),
        ),
    ] {
        f.font_data
            .insert(name.into(), FontData::from_static(data).into());
    }
    f.families.get_mut(&prop).unwrap().insert(0, "ui".into());
    ph::add_to_fonts(&mut f, ph::Variant::Regular);
    let mut family = f.families[&prop].clone();
    if f.font_data.contains_key("bold") {
        family.insert(0, "bold".into())
    }
    f.families.insert(FontFamily::Name("strong".into()), family);
    c.set_fonts(f);
}
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}
pub fn icon(u: &mut Ui, g: &str, h: &str, col: Color32) -> bool {
    u.add(
        Button::new(RichText::new(g).size(18.).color(col))
            .min_size(vec2(26., 28.))
            .frame(false),
    )
    .on_hover_text(h)
    .clicked()
}
pub fn label(u: &mut Ui, t: &str, size: f32, col: Color32) {
    u.label(RichText::new(t).size(size).color(col));
}
pub fn tags(s: &str) -> Vec<String> {
    let mut v: Vec<_> = crate::tagui::spans(s).into_iter().map(|(_, t)| t).collect();
    v.sort();
    v.dedup();
    v
}

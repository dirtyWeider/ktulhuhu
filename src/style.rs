use egui::*;
use egui_phosphor as ph;
pub const THEMES: [(&str, u32, u32, u32, u32); 32] = [
    ("Coral", 0xf4f3f2, 0xffffff, 0x28272a, 0xd94743),
    ("Papyrus", 0xece3d0, 0xfff9ea, 0x443626, 0xae512a),
    ("Matcha", 0xe0ebe2, 0xf6fcf6, 0x1d3b31, 0x147659),
    ("Lilac", 0xece6f6, 0xfbf9ff, 0x332947, 0x8150c0),
    ("Sakura", 0xf8e4e9, 0xfff9fa, 0x482832, 0xb93768),
    ("Lagoon", 0xdcecf2, 0xf8fcff, 0x193442, 0x087d99),
    ("Graphite", 0xe6e7ea, 0xffffff, 0x202126, 0x485267),
    ("Honey", 0xffedc9, 0xfffcf5, 0x48351b, 0x995000),
    ("Abyss", 0x13181f, 0x1c232d, 0xe8ecf1, 0x68d5bf),
    ("Midnight", 0x090e14, 0x121d2b, 0xeaf0f3, 0x5bc4dc),
    ("Magma", 0x171719, 0x222225, 0xf5f2ee, 0xff7566),
    ("Taiga", 0x0d201e, 0x142d28, 0xe2f3e7, 0x8bdeb0),
    ("Pulsar", 0x24192f, 0x322341, 0xf4eaff, 0xe2a8ff),
    ("Mocha", 0x221b19, 0x302724, 0xf6e9dc, 0xf6bb83),
    ("Bordeaux", 0x26171e, 0x38222b, 0xffedf5, 0xff90b4),
    ("Eclipse", 0x070809, 0x101113, 0xf1f1f1, 0xffcf64),
    ("Dracula", 0x21222c, 0x282a36, 0xf8f8f2, 0xbd93f9),
    ("Nord", 0x242933, 0x2e3440, 0xeceff4, 0x88c0d0),
    ("Tokyo Night", 0x16161e, 0x1a1b26, 0xc0caf5, 0x7aa2f7),
    ("Gruvbox Dark", 0x1d2021, 0x282828, 0xebdbb2, 0xfabd2f),
    ("Catppuccin Mocha", 0x11111b, 0x1e1e2e, 0xcdd6f4, 0xf5c2e7),
    ("Catppuccin Latte", 0xdce0e8, 0xeff1f5, 0x4c4f69, 0x8839ef),
    ("Solarized Dark", 0x001e26, 0x002b36, 0xb4c3c4, 0x49c1b6),
    ("Solarized Light", 0xeee8d5, 0xfdf6e3, 0x455b63, 0x166da7),
    ("One Dark", 0x21252b, 0x282c34, 0xd4dae5, 0x61afef),
    ("Monokai", 0x1d1e19, 0x272822, 0xf8f8f2, 0xa6e22e),
    ("Rose Pine", 0x14121e, 0x191724, 0xe0def4, 0xebbcba),
    ("Rose Pine Dawn", 0xf2e9e1, 0xfaf4ed, 0x575279, 0x905578),
    ("Everforest", 0x232a2e, 0x2d353b, 0xd3c6aa, 0xa7c080),
    ("Iceberg", 0x10121a, 0x161821, 0xc6c8d1, 0x89b8c2),
    ("Paper Color", 0xe2e2e2, 0xeeeeee, 0x343434, 0x005f87),
    ("Night Owl", 0x000e1a, 0x011627, 0xd6deeb, 0x82aaff),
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
    let mut v = if bg.g() > 150 {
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
            "code",
            include_bytes!("../assets/JetBrainsMono-Book.ttf").as_slice(),
        ),
        (
            "ui",
            include_bytes!("../assets/Manrope-Book.ttf").as_slice(),
        ),
        (
            "bold",
            include_bytes!("../assets/Manrope-Bold.ttf").as_slice(),
        ),
    ] {
        f.font_data
            .insert(name.into(), FontData::from_static(data).into());
    }
    f.families.get_mut(&prop).unwrap().insert(0, "ui".into());
    f.families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .insert(0, "code".into());
    ph::add_to_fonts(&mut f, ph::Variant::Regular);
    f.font_data.insert(
        "symbols".into(),
        FontData::from_static(include_bytes!("../assets/Symbols.ttf")).into(),
    );
    for list in f.families.values_mut() {
        list.push("symbols".into());
    }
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
    let (rect, response) = u.allocate_exact_size(vec2(28., 28.), Sense::click());
    if response.hovered() || response.has_focus() || response.is_pointer_button_down_on() {
        u.painter().rect_filled(
            rect,
            7,
            col.gamma_multiply(if response.is_pointer_button_down_on() {
                0.32
            } else {
                0.19
            }),
        );
    }
    u.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        g,
        FontId::proportional(18.),
        col,
    );
    response
        .on_hover_cursor(CursorIcon::PointingHand)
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

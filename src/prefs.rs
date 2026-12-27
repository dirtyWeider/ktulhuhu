use super::*;
#[derive(Clone, Copy, PartialEq)]
pub struct Options {
    pub size: f32,
    pub code: f32,
    pub spacing: f32,
    pub width: f32,
    pub hide: bool,
    pub minutes: usize,
    pub expanded: bool,
    pub tools: bool,
    pub icon: usize,
}
impl Options {
    pub fn get(db: &Db) -> Self {
        let read = |id: i32, default: usize| {
            db.0.query_row("SELECT theme FROM prefs WHERE id=?", [id], |r| {
                r.get::<_, usize>(0)
            })
            .unwrap_or(default)
        };
        Self {
            size: read(2, 15).clamp(12, 26) as f32,
            code: read(3, 14).clamp(11, 24) as f32,
            spacing: read(4, 150).clamp(110, 220) as f32 / 100.,
            width: read(5, 705).clamp(410, 980) as f32,
            hide: read(6, 1) != 0,
            minutes: read(7, 5).clamp(1, 60),
            expanded: read(9, 0) != 0,
            tools: read(10, 1) != 0,
            icon: read(8, 0).min(15),
        }
    }
    pub fn save(self, db: &Db) -> Res<()> {
        for (i, v) in [
            self.size as usize,
            self.code as usize,
            (self.spacing * 100.).round() as usize,
            self.width as usize,
            self.hide as usize,
            self.minutes,
            self.icon,
            self.expanded as usize,
            self.tools as usize,
        ]
        .iter()
        .enumerate()
        {
            db.0.execute("INSERT OR REPLACE INTO prefs VALUES(?,?)", [i + 2, *v])
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}
const COLORS: [u32; 16] = [
    0xe62728, 0x2975eb, 0xd72c71, 0xf19294, 0xec6b23, 0xe3aa38, 0x63ac42, 0x349b7e, 0x138fa8,
    0x4abde3, 0x64879a, 0x305488, 0x9881d4, 0xb544d5, 0x93969a, 0x24252a,
];
pub fn logo_bytes(i: usize) -> image::RgbaImage {
    let mut img = image::load_from_memory(include_bytes!("../icon.png"))
        .unwrap()
        .into_rgba8();
    if i != 0 {
        let color = rgb(COLORS[i]);
        for (_, y, p) in img.enumerate_pixels_mut() {
            let white = p[1] as f32 / 255.;
            for j in 0..3 {
                p[j] = (white * 255. + (1. - white) * (color[j] as f32 + (128. - y as f32) * 0.18))
                    as u8;
            }
        }
    }
    img
}
pub fn logo(c: &Context, i: usize) -> TextureHandle {
    c.load_texture(
        format!("icon{i}"),
        ColorImage::from_rgba_unmultiplied([256, 256], &logo_bytes(i)),
        TextureOptions::LINEAR,
    )
}
impl App {
    pub fn unlock_view(&mut self, c: &Context, z: bool) -> Res<()> {
        let (enter, mods) = c.input(|i| (i.key_pressed(eg::Key::Enter), i.modifiers));
        let can_move = z && self.current().is_some();
        let sc = self.scene.get_or_insert_with(|| {
            let img = image::load_from_memory(include_bytes!("../assets/lock.png"))
                .unwrap()
                .into_rgba8();
            c.load_texture(
                "mountains",
                ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    &img,
                ),
                TextureOptions::LINEAR,
            )
        });
        let mut submit = false;
        let mut back = false;
        CentralPanel::default()
            .frame(Frame::new().fill(rgb(0x101b29)))
            .show(c, |u| {
                let r = u.max_rect();
                let h = (r.height() - 144.).min(r.width() / 2.);
                let area = Rect::from_center_size(
                    pos2(r.center().x, r.top() + (r.height() - 144.) / 2.),
                    vec2(h * 2., h),
                );
                u.painter().image(
                    sc.id(),
                    area,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
                u.add_space(r.height() - if z { 164. } else { 131. });
                u.vertical_centered(|u| {
                    if !self.unlocking {
                        let (r, res) = u.allocate_exact_size(vec2(48., 48.), Sense::click());
                        u.painter()
                            .circle_stroke(r.center(), 23., Stroke::new(1., rgb(0x344559)));
                        for dx in [-10., 0., 10.] {
                            u.painter()
                                .circle_filled(r.center() + vec2(dx, 0.), 3., rgb(0xffbb42));
                        }
                        u.add_space(12.);
                        if res.clicked()
                            || u.add(
                                Button::new(
                                    RichText::new("Разблокировать ktilhuhu")
                                        .font(bold(17.))
                                        .color(Color32::WHITE),
                                )
                                .frame(false),
                            )
                            .clicked()
                            || c.input(|i| {
                                i.key_pressed(eg::Key::Enter)
                                    || i.events.iter().any(|e| matches!(e, Event::Text(_)))
                            })
                        {
                            c.input(|i| {
                                for event in &i.events {
                                    if let Event::Text(t) = event {
                                        self.pw.push_str(t)
                                    }
                                }
                            });
                            self.unlocking = true;
                            c.request_repaint()
                        }
                    } else {
                        u.label(
                            RichText::new(if self.move_note {
                                "Скрыть заметку"
                            } else if z {
                                "Открыть сейф"
                            } else {
                                "Разблокировать ktilhuhu"
                            })
                            .font(bold(17.))
                            .color(Color32::WHITE),
                        );
                        u.add_space(9.);
                        let pass = u.add(
                            TextEdit::singleline(&mut self.pw)
                                .password(true)
                                .hint_text("Пароль")
                                .desired_width(252.)
                                .margin(Margin::same(8))
                                .font(FontId::proportional(16.)),
                        );
                        pass.request_focus();
                        if can_move {
                            u.checkbox(
                                &mut self.move_note,
                                "Перенести текущую заметку в личный раздел",
                            );
                        }
                        submit = u
                            .add(
                                Button::new(
                                    RichText::new(if self.move_note {
                                        format!("Перенести   {}", ic::ARROW_ELBOW_DOWN_LEFT)
                                    } else {
                                        format!("Открыть   {}", ic::ARROW_ELBOW_DOWN_LEFT)
                                    })
                                    .color(rgb(0xffbe53)),
                                )
                                .frame(false),
                            )
                            .clicked()
                            || enter;
                        if z {
                            back = u.button("Отмена").clicked()
                        }
                        if c.input(|i| i.key_pressed(eg::Key::Escape)) {
                            if z {
                                back = true
                            } else {
                                self.pw.zeroize();
                                self.unlocking = false
                            }
                        }
                    }
                });
            });
        if back {
            self.clear();
            self.unlocking = false;
            self.page = Page::Desk;
            c.memory_mut(|m| m.data.clear())
        }
        if submit && !back {
            let setup = !z && !self.configured[1] && enter && mods.ctrl && mods.shift;
            let res = if setup {
                self.begin_enrollment()
            } else {
                self.auth(z, false)
            };
            self.pw.zeroize();
            c.memory_mut(|m| m.data.clear());
            res?
        }
        Ok(())
    }
    pub fn preferences(&mut self, c: &Context, p: Palette) -> Res<()> {
        let before = self.options;
        let mut close = c.input(|i| i.key_pressed(eg::Key::Escape));
        if self.recording && self.zone {
            if close {
                self.recording = false;
                close = false
            } else {
                self.record_key(c)?
            }
        }
        let pages = [
            (ic::SLIDERS_HORIZONTAL, "Общие"),
            (ic::TEXT_AA, "Типографика"),
            (ic::PALETTE, "Темы"),
            (ic::PAINT_BRUSH, "Значок"),
            (ic::SHIELD, "Защита"),
        ];
        let mut result = Ok(());
        CentralPanel::default()
            .frame(Frame::new().fill(p.side))
            .show(c, |u| {
                let bounds = u.max_rect().shrink(16.);
                let panel =
                    Rect::from_center_size(bounds.center(), bounds.size().min(vec2(836., 558.)));
                let divider = panel.left() + 209.;
                let painter = u.painter().clone();
                painter.rect_filled(panel, 19, p.bg);
                painter
                    .with_clip_rect(Rect::from_min_max(panel.min, pos2(divider, panel.bottom())))
                    .rect_filled(panel, 19, mix(p.bg, p.fg, 4));
                painter.rect_stroke(panel, 19, Stroke::new(1., p.line), StrokeKind::Inside);
                painter.vline(divider, panel.y_range(), Stroke::new(1., p.line));
                let left = panel.left() + 16.;
                painter.text(
                    pos2(left + 12., panel.top() + 40.),
                    Align2::LEFT_CENTER,
                    "Настройки",
                    bold(21.),
                    p.fg,
                );
                for (i, (glyph, name)) in pages.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        pos2(left, panel.top() + 87. + 46. * i as f32),
                        vec2(177., 40.),
                    );
                    let hit = u
                        .interact(rect, Id::new(("settings", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if hit.clicked() {
                        self.tab = i;
                        self.recording = false
                    }
                    let selected = self.tab == i;
                    if selected || hit.hovered() {
                        painter.rect_filled(
                            rect,
                            10,
                            if selected {
                                mix(p.bg, p.ac, 18)
                            } else {
                                mix(p.bg, p.fg, 9)
                            },
                        );
                    }
                    let pos = rect.left_center();
                    painter.text(
                        pos + vec2(22., 0.),
                        Align2::CENTER_CENTER,
                        glyph,
                        FontId::proportional(20.),
                        if selected { p.ac } else { p.dim },
                    );
                    painter.text(
                        pos + vec2(44., 0.),
                        Align2::LEFT_CENTER,
                        *name,
                        if selected {
                            bold(15.)
                        } else {
                            FontId::proportional(15.)
                        },
                        if selected { p.ac } else { p.fg },
                    );
                }
                painter.text(
                    pos2(left + 12., panel.bottom() - 29.),
                    Align2::LEFT_CENTER,
                    concat!("ktilhuhu   ", env!("CARGO_PKG_VERSION")),
                    FontId::proportional(13.),
                    p.dim,
                );
                painter.text(
                    pos2(divider + 30., panel.top() + 40.),
                    Align2::LEFT_CENTER,
                    pages[self.tab].1,
                    bold(24.),
                    p.fg,
                );
                let x = Rect::from_center_size(panel.right_top() + vec2(-36., 39.), vec2(32., 32.));
                let hit = u
                    .interact(x, Id::new("settings-close"), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text("Закрыть   Esc");
                painter.circle_filled(
                    x.center(),
                    16.,
                    if hit.hovered() {
                        p.sel
                    } else {
                        mix(p.bg, p.fg, 7)
                    },
                );
                painter.text(
                    x.center(),
                    Align2::CENTER_CENTER,
                    ic::X,
                    FontId::proportional(16.),
                    p.fg,
                );
                close |= hit.clicked();
                let content = Rect::from_min_max(
                    pos2(divider + 30., panel.top() + 84.),
                    panel.max - vec2(22., 22.),
                );
                let mut body = u.new_child(
                    UiBuilder::new()
                        .max_rect(content)
                        .layout(Layout::top_down(Align::Min)),
                );
                body.set_clip_rect(content);
                body.spacing_mut().item_spacing = vec2(10., 10.);
                ScrollArea::vertical()
                    .id_salt(("settings-scroll", self.tab, self.zone))
                    .auto_shrink([false, false])
                    .show(&mut body, |u| {
                        u.set_width(content.width() - 13.);
                        match self.tab {
                            0 => self.general(u, p),
                            1 => self.typography(u, p),
                            2 => result = self.themes(u, p),
                            3 => self.icon_picker(u, p),
                            _ => self.security(u, p),
                        }
                    });
            });
        if close {
            self.page = Page::Desk;
            self.recording = false
        }
        if self.options != before {
            self.options.save(&self.db)?
        }
        result
    }
    fn general(&mut self, u: &mut Ui, p: Palette) {
        card(u, p, |u| {
            switch(u, p, "Скрывать разметку Markdown", &mut self.options.hide);
            switch(u, p, "Панель форматирования", &mut self.options.tools);
            switch(
                u,
                p,
                "Закреплённые и задачи в меню",
                &mut self.options.expanded,
            );
        });
        u.add_space(6.);
        heading(u, "Быстрые команды", p);
        card(u, p, |u| {
            for (t, k) in [
                ("Новая заметка", "Ctrl + N"),
                ("Поиск в заметке", "Ctrl + F"),
                ("Поиск по заметкам", "Ctrl + Shift + F"),
                ("Блокировка", "Ctrl + L"),
                ("Режим фокуса", "F11"),
            ] {
                let (r, _) = u.allocate_exact_size(vec2(u.available_width(), 25.), Sense::hover());
                u.painter().text(
                    r.left_center(),
                    Align2::LEFT_CENTER,
                    t,
                    FontId::proportional(14.),
                    p.fg,
                );
                let key = u.painter().layout_no_wrap(k.into(), bold(12.), p.dim);
                let rect = Rect::from_center_size(
                    r.right_center() - vec2(key.size().x / 2. + 9., 0.),
                    vec2(key.size().x + 18., 24.),
                );
                u.painter().rect_filled(rect, 6, mix(p.bg, p.fg, 10));
                u.painter()
                    .galley(rect.center() - key.size() * 0.5, key, p.dim);
            }
        });
    }
    fn typography(&mut self, u: &mut Ui, p: Palette) {
        card(u, p, |u| {
            u.label(RichText::new("Вечер у озера").font(bold(self.options.size + 8.)));
            label(
                u,
                "Небо темнеет, и на воде загораются огни.",
                self.options.size,
                p.fg,
            );
            u.label(
                RichText::new("let stars = 42;")
                    .monospace()
                    .size(self.options.code)
                    .color(p.ac),
            );
        });
        u.add_space(5.);
        card(u, p, |u| {
            u.spacing_mut().slider_width = 245.;
            u.visuals_mut().selection.bg_fill = p.ac;
            Grid::new("type").spacing([32., 17.]).show(u, |u| {
                for (t, v, range, step) in [
                    ("Размер текста", &mut self.options.size, 12.0..=26., 1.),
                    ("Размер кода", &mut self.options.code, 11.0..=24., 1.),
                    ("Интервал строк", &mut self.options.spacing, 1.1..=2.2, 0.05),
                    ("Ширина текста", &mut self.options.width, 410.0..=980., 1.),
                ] {
                    label(u, t, 14., p.fg);
                    u.add(Slider::new(v, range).step_by(step).trailing_fill(true));
                    u.end_row();
                }
            });
        });
        u.horizontal(|u| {
            label(u, "Manrope  ·  JetBrains Mono", 13., p.dim);
            u.with_layout(Layout::right_to_left(Align::Center), |u| {
                if u.button("По умолчанию").clicked() {
                    self.options.size = 15.;
                    self.options.code = 14.;
                    self.options.spacing = 1.5;
                    self.options.width = 705.;
                }
            });
        });
    }
    fn themes(&mut self, u: &mut Ui, p: Palette) -> Res<()> {
        let width = (u.available_width() - 20.) / 3.;
        let mut result = Ok(());
        for group in [true, false] {
            heading(
                u,
                if group {
                    "Тёмные"
                } else {
                    "Светлые"
                },
                p,
            );
            let items = THEMES
                .iter()
                .enumerate()
                .filter(|(_, t)| (rgb(t.2).g() <= 150) == group)
                .collect::<Vec<_>>();
            for row in items.chunks(3) {
                u.horizontal(|u| {
                    for &(i, &(name, side, bg, fg, ac)) in row {
                        let (r, res) = u.allocate_exact_size(vec2(width, 99.), Sense::click());
                        let a = u.painter();
                        a.rect_filled(r, 12, rgb(bg));
                        a.text(
                            r.min + vec2(13., 12.),
                            Align2::LEFT_TOP,
                            name,
                            bold(14.),
                            rgb(fg),
                        );
                        a.text(
                            r.min + vec2(13., 38.),
                            Align2::LEFT_TOP,
                            "Текст заметки",
                            FontId::proportional(13.),
                            mix(rgb(fg), rgb(bg), 22),
                        );
                        for (j, tone) in [rgb(side), rgb(ac), mix(rgb(ac), rgb(fg), 50), rgb(fg)]
                            .into_iter()
                            .enumerate()
                        {
                            let pos = r.left_bottom() + vec2(20. + j as f32 * 20., -22.);
                            a.circle(pos, 6., tone, Stroke::new(1., mix(rgb(fg), rgb(bg), 75)));
                        }
                        if i == self.theme {
                            a.text(
                                r.max - vec2(21., 22.),
                                Align2::CENTER_CENTER,
                                ic::CHECK_CIRCLE,
                                FontId::proportional(20.),
                                rgb(ac),
                            );
                        }
                        a.rect_stroke(
                            r,
                            12,
                            if i == self.theme || res.hovered() {
                                Stroke::new(2., rgb(ac))
                            } else {
                                Stroke::new(1., p.line)
                            },
                            StrokeKind::Inside,
                        );
                        if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                            result = self
                                .db
                                .0
                                .execute("INSERT OR REPLACE INTO prefs VALUES(1,?)", [i])
                                .map(|_| self.theme = i)
                                .map_err(|e| e.to_string());
                        }
                    }
                });
            }
        }
        result
    }
    fn icon_picker(&mut self, u: &mut Ui, p: Palette) {
        if self.icons.is_empty() {
            self.icons = (0..16).map(|i| logo(u.ctx(), i)).collect()
        }
        label(u, "Цвет значка в приложении и в окне Windows", 14., p.dim);
        let width = (u.available_width() - 30.) / 4.;
        for row in 0..4 {
            u.horizontal(|u| {
                for i in row * 4..row * 4 + 4 {
                    let (r, res) = u.allocate_exact_size(vec2(width, 89.), Sense::click());
                    if self.options.icon == i || res.hovered() {
                        u.painter().rect_filled(r, 12, p.sel);
                    }
                    if self.options.icon == i {
                        u.painter()
                            .rect_stroke(r, 12, Stroke::new(1., p.ac), StrokeKind::Inside);
                    }
                    eg::Image::new(&self.icons[i])
                        .paint_at(u, Rect::from_center_size(r.center(), vec2(64., 64.)));
                    if res.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                        self.options.icon = i;
                        self.logo = self.icons[i].clone()
                    }
                }
            });
        }
    }
    fn security(&mut self, u: &mut Ui, p: Palette) {
        let enabled = self.configured[self.zone as usize];
        card(u, p, |u| {
            u.horizontal(|u| {
                let (r, _) = u.allocate_exact_size(vec2(48., 48.), Sense::hover());
                u.painter().circle_filled(r.center(), 24., p.sel);
                u.painter().text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    if enabled { ic::LOCK_KEY } else { ic::LOCK_OPEN },
                    FontId::proportional(25.),
                    p.ac,
                );
                u.vertical(|u| {
                    u.set_width(245.);
                    heading(
                        u,
                        if self.zone {
                            "Личный раздел"
                        } else {
                            "Вход в приложение"
                        },
                        p,
                    );
                    label(
                        u,
                        if enabled {
                            "Пароль установлен"
                        } else {
                            "Пароль не задан"
                        },
                        13.,
                        p.dim,
                    );
                });
                u.with_layout(Layout::right_to_left(Align::Center), |u| {
                    if u.add(
                        Button::new(
                            RichText::new(if enabled {
                                "Изменить пароль"
                            } else {
                                "Задать пароль"
                            })
                            .color(p.ac)
                            .font(bold(14.)),
                        )
                        .fill(p.sel)
                        .min_size(vec2(157., 36.))
                        .corner_radius(10),
                    )
                    .clicked()
                    {
                        self.clear();
                        self.page = Page::Password(self.zone, true)
                    }
                });
            });
        });
        u.add_space(7.);
        heading(u, "Автоблокировка", p);
        card(u, p, |u| {
            label(
                u,
                if enabled {
                    "Блокировать после бездействия"
                } else {
                    "Задайте пароль, чтобы включить блокировку."
                },
                14.,
                p.fg,
            );
            u.add_enabled_ui(enabled, |u| {
                u.horizontal(|u| {
                    u.spacing_mut().item_spacing.x = 6.;
                    for m in [1, 3, 5, 10, 15, 30, 60] {
                        let on = self.options.minutes == m;
                        let text = if m == 60 {
                            "1 ч".into()
                        } else {
                            format!("{m} мин")
                        };
                        if u.add(
                            Button::new(RichText::new(text).size(13.).color(if on {
                                p.ac
                            } else {
                                p.fg
                            }))
                            .corner_radius(9)
                            .fill(if on { p.sel } else { p.bg })
                            .min_size(vec2(65., 32.)),
                        )
                        .clicked()
                        {
                            self.options.minutes = m
                        }
                    }
                });
            });
        });
        if self.zone {
            card(u, p, |u| {
                u.horizontal(|u| {
                    label(u, "Быстрый доступ", 14., p.fg);
                    if u.button(if self.recording {
                        "Нажмите сочетание…".into()
                    } else {
                        self.key_name()
                    })
                    .clicked()
                    {
                        self.recording = !self.recording
                    }
                });
                label(u, "Ctrl + Shift или Ctrl + Alt и буква", 13., p.dim);
            });
        }
        u.add_space(5.);
        label(
            u,
            "Забытый пароль восстановить нельзя. Сохраните его в менеджере паролей.",
            13.,
            p.dim,
        );
    }
}

fn heading(u: &mut Ui, text: &str, p: Palette) {
    u.label(RichText::new(text).font(bold(16.)).color(p.fg));
}
fn card(u: &mut Ui, p: Palette, content: impl FnOnce(&mut Ui)) {
    let width = u.available_width();
    Frame::new()
        .fill(mix(p.bg, p.fg, 5))
        .corner_radius(14)
        .inner_margin(17)
        .show(u, |u| {
            u.set_width(width - 34.);
            content(u);
        });
}
fn switch(u: &mut Ui, p: Palette, text: &str, value: &mut bool) {
    let (r, hit) = u.allocate_exact_size(vec2(u.available_width(), 32.), Sense::click());
    if hit.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        *value = !*value
    }
    let paint = u.painter();
    paint.text(
        r.left_center(),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(14.),
        p.fg,
    );
    let center = r.right_center() - vec2(20., 0.);
    paint.rect_filled(
        Rect::from_center_size(center, vec2(40., 23.)),
        12,
        if *value { p.ac } else { mix(p.bg, p.fg, 26) },
    );
    paint.circle_filled(
        center + vec2(if *value { 8.5 } else { -8.5 }, 0.),
        8.5,
        if *value && p.bg.g() < 150 {
            p.bg
        } else {
            Color32::WHITE
        },
    );
}

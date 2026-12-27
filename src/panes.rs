use super::*;
fn entry(
    u: &mut Ui,
    p: Palette,
    g: &str,
    name: &str,
    on: bool,
    level: usize,
    branch: Option<bool>,
) -> (bool, bool, Response) {
    let (r, res) = u.allocate_exact_size(vec2(u.available_width(), 27.), Sense::click());
    if on || res.hovered() {
        u.painter().rect_filled(
            r,
            7,
            if on {
                rgb(0x7051b6)
            } else {
                mix(p.side, p.fg, 8)
            },
        );
    }
    let pos = r.left_center() + vec2(12. + level.min(6) as f32 * 14., 0.);
    let a = u.painter().with_clip_rect(r.intersect(u.clip_rect()));
    let col = if on { Color32::WHITE } else { p.ac };
    if let Some(closed) = branch {
        a.text(
            pos,
            Align2::CENTER_CENTER,
            if closed {
                ic::CARET_RIGHT
            } else {
                ic::CARET_DOWN
            },
            FontId::proportional(12.),
            col,
        );
    }
    a.text(
        pos + vec2(22., 0.),
        Align2::CENTER_CENTER,
        g,
        FontId::proportional(17.),
        col,
    );
    a.text(
        pos + vec2(43., 0.),
        Align2::LEFT_CENTER,
        name,
        if on {
            bold(13.)
        } else {
            FontId::proportional(13.)
        },
        if on {
            Color32::WHITE
        } else {
            mix(p.side, p.fg, 80)
        },
    );
    let arrow = res.clicked()
        && branch.is_some()
        && res
            .interact_pointer_pos()
            .is_some_and(|x| x.x < pos.x + 12.);
    (res.clicked() && !arrow, arrow, res)
}
fn circle(u: &mut Ui, p: Palette, g: &str, h: &str) -> bool {
    let (r, res) = u.allocate_exact_size(vec2(34., 34.), Sense::click());
    let a = u.painter();
    a.circle_filled(
        r.center(),
        17.,
        mix(p.bg, p.fg, if res.hovered() { 20 } else { 10 }),
    );
    a.text(
        r.center(),
        Align2::CENTER_CENTER,
        g,
        FontId::proportional(19.),
        p.ac,
    );
    res.on_hover_text(h).clicked()
}
fn tag_icon(name: &str, branch: bool) -> &'static str {
    match name {
        "linux" => ic::LINUX_LOGO,
        "windows" => ic::WINDOWS_LOGO,
        "os" => ic::STACK,
        "job" | "работа" => ic::BRIEFCASE,
        "auto" => ic::CAR,
        "hardware" => ic::CPU,
        "фото" => ic::CAMERA,
        "книги" => ic::BOOK_OPEN,
        "поездки" => ic::MAP_PIN,
        "password" => ic::KEY,
        "личное" => ic::HEART,
        _ if branch => ic::FOLDER_OPEN,
        _ => ic::HASH,
    }
}
const SECTIONS: [(&str, &str); 5] = [
    (ic::NOTE, "Заметки"),
    (ic::PUSH_PIN, "Закреплённые"),
    (ic::CHECK_SQUARE, "Задачи"),
    (ic::ARCHIVE, "Архив"),
    (ic::TRASH, "Корзина"),
];
impl App {
    fn section_title(&self) -> (&'static str, &str) {
        if !self.tag.is_empty() {
            let name = self.tag.rsplit('/').next().unwrap();
            let index = self.tag_ui.info(&self.tag).0;
            let glyph = if index != 0 {
                tagui::ICONS[index].1
            } else {
                let prefix = format!("{}/", self.tag);
                let branch = self
                    .notes
                    .iter()
                    .filter(|n| n.state == 0)
                    .any(|n| tags(&n.text).iter().any(|t| t.starts_with(&prefix)));
                tag_icon(name, branch)
            };
            (glyph, name)
        } else if self.zone && self.filter == 0 {
            (ic::LOCK_KEY, "Личный раздел")
        } else {
            SECTIONS[self.filter]
        }
    }

    pub fn nav(&mut self, c: &Context, p: Palette) -> Res<()> {
        let mut result = Ok(());
        SidePanel::left("nav")
            .default_width(228.)
            .width_range(170.0..=330.)
            .frame(Frame::new().fill(p.side).inner_margin(9))
            .show(c, |u| {
                u.horizontal(|u| {
                    u.with_layout(Layout::right_to_left(Align::Center), |u| {
                        if icon(u, ic::SLIDERS_HORIZONTAL, "Настройки", p.ac) {
                            self.page = Page::Themes
                        }
                        if (self.zone || self.configured[0])
                            && icon(u, ic::LOCK_KEY, "Блокировка   Ctrl+L", p.ac)
                        {
                            result = self.lock(c)
                        }
                    });
                });
                u.add_space(13.);
                u.spacing_mut().item_spacing.y = 1.;
                let expanded = self.options.expanded;
                for (i, (g, t)) in SECTIONS.iter().enumerate() {
                    if !expanded && (i == 1 || i == 2) {
                        continue;
                    }
                    let (click, toggle, _) = entry(
                        u,
                        p,
                        g,
                        t,
                        self.filter == i && self.tag.is_empty(),
                        usize::from(i == 1 || i == 2),
                        if i == 0 { Some(!expanded) } else { None },
                    );
                    if toggle {
                        self.options.expanded = !expanded;
                        result = self.options.save(&self.db)
                    }
                    if click {
                        self.filter = i;
                        self.tag.clear();
                        self.query.clear()
                    }
                }
                if self.zone && entry(u, p, ic::LOCK_OPEN, "Закрыть раздел", false, 0, None).0
                {
                    result = self.toggle_zone(c)
                }
                if !self.tag_ui.workspace.is_empty()
                    && entry(u, p, ic::ARROW_LEFT, "Все теги", false, 0, None).0
                {
                    self.tag_ui.workspace.clear();
                    self.tag.clear();
                    self.filter = 0;
                    self.query.clear()
                }
                u.add_space(18.);
                let mut ts = std::collections::BTreeSet::new();
                for n in self.notes.iter().filter(|n| n.state == 0) {
                    for t in tags(&n.text) {
                        for (i, _) in t.match_indices('/') {
                            ts.insert(t[..i].to_string());
                        }
                        ts.insert(t);
                    }
                }
                ScrollArea::vertical().id_salt("tree").show(u, |u| {
                    if ts.is_empty() {
                        label(u, "    Добавьте #тег в текст", 12., p.dim)
                    }
                    let mut paths: Vec<_> = ts
                        .iter()
                        .filter(|t| tagui::inside(t, &self.tag_ui.workspace))
                        .collect();
                    paths.sort_by_cached_key(|t| {
                        let mut full = String::new();
                        t.split('/')
                            .map(|part| {
                                if !full.is_empty() {
                                    full.push('/')
                                }
                                full.push_str(part);
                                (!self.tag_ui.info(&full).1, part.to_string())
                            })
                            .collect::<Vec<_>>()
                    });
                    for t in paths {
                        if t.match_indices('/').any(|(i, _)| {
                            tagui::inside(&t[..i], &self.tag_ui.workspace)
                                && self.closed.contains(&t[..i])
                        }) {
                            continue;
                        }
                        let prefix = format!("{t}/");
                        let branch = ts
                            .range(prefix.clone()..)
                            .next()
                            .is_some_and(|x| x.starts_with(&prefix));
                        let name = t.rsplit('/').next().unwrap();
                        let (idx, pinned) = self.tag_ui.info(t);
                        let (click, toggle, res) = entry(
                            u,
                            p,
                            if idx == 0 {
                                tag_icon(name, branch)
                            } else {
                                tagui::ICONS[idx].1
                            },
                            name,
                            *t == self.tag,
                            t.matches('/')
                                .count()
                                .saturating_sub(self.tag_ui.workspace.matches('/').count()),
                            branch.then(|| self.closed.contains(t)),
                        );
                        if pinned {
                            u.painter().text(
                                res.rect.right_center() - vec2(12., 0.),
                                Align2::CENTER_CENTER,
                                ic::PUSH_PIN,
                                FontId::proportional(14.),
                                p.ac,
                            );
                        }
                        res.context_menu(|u| {
                            u.set_min_width(242.);
                            for (j, (g, txt)) in [
                                (
                                    ic::PUSH_PIN,
                                    if pinned {
                                        "Открепить тег"
                                    } else {
                                        "Прикрепить тег"
                                    },
                                ),
                                (ic::PENCIL_SIMPLE, "Редактировать тег"),
                                (ic::FRAME_CORNERS, "Использовать как рабочую область"),
                                (ic::TRASH, "Удалить тег"),
                            ]
                            .iter()
                            .enumerate()
                            {
                                if j == 3 {
                                    u.separator();
                                }
                                if u.button(RichText::new(format!("{g}   {txt}")).size(14.))
                                    .clicked()
                                {
                                    match j {
                                        0 => result = self.pin_tag(t),
                                        1 | 3 => {
                                            self.tag_ui.start(t, j == 3);
                                            self.page = Page::Tag;
                                        }
                                        _ => {
                                            self.tag_ui.workspace = t.clone();
                                            self.closed.clear();
                                            self.filter = 0;
                                            self.query.clear();
                                            self.tag = t.clone();
                                        }
                                    }
                                    u.close_menu()
                                }
                            }
                        });
                        if toggle && !self.closed.remove(t) {
                            self.closed.insert(t.clone());
                        }
                        if click {
                            self.tag = t.clone();
                            self.filter = 0;
                            self.query.clear()
                        }
                    }
                });
            });
        result
    }
    pub fn list(&mut self, c: &Context, p: Palette) -> Res<()> {
        let mut add = false;
        SidePanel::left("list")
            .default_width(302.)
            .width_range(220.0..=390.)
            .frame(Frame::new().fill(p.bg).inner_margin(10))
            .show(c, |u| {
                u.horizontal(|u| {
                    if icon(u, ic::SIDEBAR, "Теги", p.ac) {
                        self.compact = !self.compact
                    }
                    let (glyph, head) = self.section_title();
                    let width = (u.available_width() - 92.).max(38.);
                    let (rect, hit) = u.allocate_exact_size(vec2(width, 30.), Sense::hover());
                    let painter = u.painter().with_clip_rect(rect.intersect(u.clip_rect()));
                    let mut job =
                        egui::text::LayoutJob::simple_singleline(head.into(), bold(15.), p.fg);
                    job.wrap = egui::text::TextWrapping::truncate_at_width(width - 24.);
                    let title = u.fonts(|f| f.layout_job(job));
                    let start = rect.center() - vec2((title.size().x + 23.) * 0.5, 0.);
                    painter.text(
                        start + vec2(8., 0.),
                        Align2::CENTER_CENTER,
                        glyph,
                        FontId::proportional(18.),
                        p.ac,
                    );
                    painter.galley(start + vec2(23., -title.size().y * 0.5), title, p.fg);
                    hit.on_hover_text(if self.tag.is_empty() { head } else { &self.tag });
                    u.with_layout(Layout::right_to_left(Align::Center), |u| {
                        if circle(
                            u,
                            p,
                            ic::MAGNIFYING_GLASS,
                            "Поиск по заметкам   Ctrl+Shift+F",
                        ) {
                            self.search = !self.search;
                            if !self.search {
                                self.query.clear()
                            }
                        }
                        add = circle(u, p, ic::NOTE_PENCIL, "Создать   Ctrl+N");
                    });
                });
                u.add_space(6.);
                if self.search {
                    let r = u.add(
                        TextEdit::singleline(&mut self.query)
                            .desired_width(f32::INFINITY)
                            .margin(Margin::same(7))
                            .hint_text("Поиск по заметкам"),
                    );
                    if r.ctx.input(|i| find::shortcut(i, true))
                        || r.ctx.memory(|m| m.focused().is_none()) && self.query.is_empty()
                    {
                        r.request_focus()
                    }
                    if c.input(|i| i.key_pressed(eg::Key::Escape)) {
                        self.search = false;
                        self.query.clear()
                    }
                    u.add_space(5.);
                }
                let mut visible: Vec<_> = self
                    .notes
                    .iter()
                    .filter(|n| {
                        matches(
                            n,
                            self.filter,
                            if self.tag.is_empty() {
                                &self.tag_ui.workspace
                            } else {
                                &self.tag
                            },
                            &self.query,
                        )
                    })
                    .collect();
                visible.sort_by_key(|n| std::cmp::Reverse((n.pin, n.stamp)));
                self.overview.count = visible.len();
                if !self.overview.deselected && !visible.iter().any(|n| n.id == self.id) {
                    self.id = visible.first().map_or(-1, |n| n.id);
                    self.info = false
                }

                ScrollArea::vertical().id_salt("results").show(u, |u| {
                    for n in visible {
                        let on = self.id == n.id;
                        let width = u.available_width();
                        let (r, res) = u.allocate_exact_size(vec2(width, 94.), Sense::click());
                        if res.clicked() {
                            self.overview.deselected = on && u.input(|i| i.modifiers.ctrl);
                            self.id = if self.overview.deselected { -1 } else { n.id };
                            self.info = false;
                            self.typing = false
                        }
                        if on || res.hovered() {
                            u.painter()
                                .rect_filled(r, 6, mix(p.bg, p.fg, if on { 6 } else { 3 }));
                        } else {
                            u.painter().hline(
                                r.left() + 12. ..=r.right() - 12.,
                                r.bottom(),
                                Stroke::new(0.65, p.line),
                            );
                        }
                        let a = u
                            .painter()
                            .with_clip_rect(r.shrink(5.).intersect(u.clip_rect()));
                        let pos = r.min + vec2(12., 10.);
                        let accent = if p.bg.r() < 120 { rgb(0xffbf4e) } else { p.ac };
                        let mut job = text::LayoutJob::simple(
                            markdown::plain(title(n)),
                            bold(14.),
                            if on { accent } else { p.fg },
                            width - 24.,
                        );
                        job.wrap.max_rows = 2;
                        job.wrap.break_anywhere = false;
                        let gal = a.layout_job(job);
                        let dy = gal.size().y + 4.;
                        a.galley(pos, gal, p.fg);
                        let snip = markdown::snippet(&n.text);
                        let snip = snip.trim();
                        a.text(
                            pos + vec2(0., dy),
                            Align2::LEFT_TOP,
                            short(snip, ((width - 28.) / 7.6) as usize),
                            FontId::proportional(13.),
                            mix(p.bg, p.fg, 77),
                        );
                        let mins = (now() - n.stamp).max(0) / 60000;
                        let when = match mins {
                            0 => "только что".into(),
                            1..=59 => format!("{mins} мин назад"),
                            60..=1439 => format!("{} ч назад", mins / 60),
                            _ => format!("{} дн. назад", mins / 1440),
                        };
                        a.text(
                            pos + vec2(0., 62.),
                            Align2::LEFT_TOP,
                            format!("{} {when}", if n.pin { ic::PUSH_PIN } else { "" }),
                            FontId::proportional(12.),
                            p.dim,
                        );
                    }
                });
            });
        if add {
            self.create()?
        }
        Ok(())
    }
    pub fn editor(&mut self, c: &Context, p: Palette) -> Res<()> {
        let mut result = Ok(());
        let mut action = 0;
        CentralPanel::default()
            .frame(Frame::new().fill(p.bg).inner_margin(10))
            .show(c, |u| {
                let Some(i) = self.current() else {
                    self.overview.show(u, p);
                    if self.focus && icon(u, ic::ARROWS_IN, "Выйти из фокуса", p.ac) {
                        self.focus = false
                    }
                    return;
                };
                let n = &mut self.notes[i];
                let id = Id::new(("document", n.id, self.epoch));
                if self.tools.document != Some(id) {
                    self.tools.cell = None;
                    self.tools.range_selection = None;
                    self.tools.document = Some(id);
                }
                u.horizontal(|u| {
                    if self.focus && icon(u, ic::ARROWS_IN, "Показать панели", p.ac) {
                        self.focus = false
                    }
                    u.with_layout(Layout::right_to_left(Align::Center), |u| {
                        let bg = mix(p.bg, p.fg, 7);
                        Frame::new()
                            .fill(bg)
                            .stroke(Stroke::new(1., mix(bg, p.fg, 12)))
                            .corner_radius(15)
                            .inner_margin(Margin::symmetric(5, 6))
                            .show(u, |u| {
                                u.spacing_mut().item_spacing.x = 2.;
                                let tool =
                                    |u: &mut Ui, glyph: &'static str, tip: &str, on: bool| {
                                        let (r, hit) =
                                            u.allocate_exact_size(vec2(38., 30.), Sense::click());
                                        let hover = hit.hovered() || hit.has_focus();
                                        let fill = if hit.is_pointer_button_down_on() {
                                            30
                                        } else if hover {
                                            22
                                        } else if on {
                                            13
                                        } else {
                                            0
                                        };
                                        if fill > 0 {
                                            u.painter().rect_filled(r, 10, mix(bg, p.ac, fill));
                                        }
                                        u.painter().text(
                                            r.center(),
                                            Align2::CENTER_CENTER,
                                            glyph,
                                            FontId::proportional(19.),
                                            if on || hover { p.ac } else { p.fg },
                                        );
                                        hit.on_hover_cursor(CursorIcon::PointingHand)
                                            .on_hover_text(tip)
                                    };
                                let popup = id.with("note-actions");
                                let mut more = tool(
                                    u,
                                    ic::DOTS_THREE_VERTICAL,
                                    "Действия с заметкой",
                                    u.memory(|m| m.is_popup_open(popup)),
                                );
                                if more.clicked() {
                                    u.memory_mut(|m| m.toggle_popup(popup));
                                }
                                // Align the menu with the right edge of the toolbar.
                                more.rect.min =
                                    pos2(more.rect.right() + 6. - 258., more.rect.bottom() + 14.);
                                more.rect.max = more.rect.min + vec2(258., 0.);
                                u.spacing_mut().menu_margin = Margin::same(6);
                                u.visuals_mut().menu_corner_radius = CornerRadius::same(15);
                                u.visuals_mut().window_fill = bg;
                                u.visuals_mut().window_stroke = Stroke::new(1., mix(bg, p.fg, 13));
                                egui::popup::popup_below_widget(
                                    u,
                                    popup,
                                    &more,
                                    PopupCloseBehavior::CloseOnClick,
                                    |u| {
                                        u.spacing_mut().item_spacing.y = 2.;
                                        let mode = if self.focus {
                                            2
                                        } else if self.compact {
                                            1
                                        } else {
                                            0
                                        };
                                        let items = [
                                            (ic::COLUMNS, "Теги, список и редактор"),
                                            (ic::SIDEBAR, "Список и редактор"),
                                            (ic::ARROWS_OUT, "Только редактор"),
                                            (ic::COPY, "Копировать Markdown"),
                                            if n.pin {
                                                (ic::PUSH_PIN_SLASH, "Открепить")
                                            } else {
                                                (ic::PUSH_PIN, "Закрепить")
                                            },
                                            if n.state == 0 {
                                                (ic::ARCHIVE, "В архив")
                                            } else {
                                                (ic::ARROW_U_UP_LEFT, "Восстановить")
                                            },
                                            (ic::LOCK_OPEN, "Вернуть из сейфа"),
                                            (
                                                ic::TRASH,
                                                if n.state == 2 {
                                                    "Удалить навсегда"
                                                } else {
                                                    "В корзину"
                                                },
                                            ),
                                            (ic::GEAR, "Настройки"),
                                        ];
                                        for (i, (glyph, title)) in items.into_iter().enumerate() {
                                            if i == 6 && !self.zone {
                                                continue;
                                            }
                                            if i == 3 || i == 8 {
                                                u.separator();
                                            }
                                            let (r, hit) = u.allocate_exact_size(
                                                vec2(u.available_width(), 31.),
                                                Sense::click(),
                                            );
                                            let hit = hit.on_hover_cursor(CursorIcon::PointingHand);
                                            let ink = if i == 7 {
                                                if p.bg.g() > 150 {
                                                    rgb(0xb02a40)
                                                } else {
                                                    rgb(0xff8385)
                                                }
                                            } else {
                                                p.ac
                                            };
                                            if hit.hovered() || hit.has_focus() || i == mode {
                                                u.painter().rect_filled(
                                                    r,
                                                    9,
                                                    mix(
                                                        bg,
                                                        ink,
                                                        if hit.hovered() || hit.has_focus() {
                                                            18
                                                        } else {
                                                            10
                                                        },
                                                    ),
                                                );
                                            }
                                            let left = r.left_center();
                                            u.painter().text(
                                                left + vec2(18., 0.),
                                                Align2::CENTER_CENTER,
                                                glyph,
                                                FontId::proportional(17.),
                                                ink,
                                            );
                                            u.painter().text(
                                                left + vec2(36., 0.),
                                                Align2::LEFT_CENTER,
                                                title,
                                                FontId::proportional(14.),
                                                if i == 7 || i == mode { ink } else { p.fg },
                                            );
                                            if i == mode || i == 2 {
                                                let (suffix, color, size) = if i == mode {
                                                    (ic::CHECK, p.ac, 16.)
                                                } else {
                                                    ("F11", p.dim, 12.)
                                                };
                                                u.painter().text(
                                                    r.right_center() - vec2(12., 0.),
                                                    Align2::RIGHT_CENTER,
                                                    suffix,
                                                    FontId::proportional(size),
                                                    color,
                                                );
                                            }
                                            if hit.clicked() {
                                                action = i + 1;
                                                u.memory_mut(|m| m.close_popup());
                                            }
                                        }
                                    },
                                );
                                if tool(
                                    u,
                                    ic::MAGNIFYING_GLASS,
                                    "Найти в заметке   Ctrl+F",
                                    self.tools.find.is_open(id),
                                )
                                .clicked()
                                {
                                    if self.tools.find.is_open(id) {
                                        self.tools.find = Default::default();
                                        c.memory_mut(|m| m.request_focus(id));
                                    } else {
                                        self.tools.find.open(id);
                                    }
                                }
                                if tool(u, ic::INFO, "Статистика", self.info).clicked() {
                                    self.info = !self.info;
                                }
                                let (sep, _) = u.allocate_exact_size(vec2(6., 18.), Sense::hover());
                                u.painter().vline(
                                    sep.center().x,
                                    sep.y_range(),
                                    Stroke::new(1., mix(bg, p.fg, 16)),
                                );
                                if tool(u, ic::CODE, "Исходный Markdown", !self.options.hide)
                                    .clicked()
                                {
                                    self.options.hide = !self.options.hide;
                                    result = self.options.save(&self.db)
                                }
                                if tool(u, ic::TEXT_AA, "Панель форматирования", self.options.tools)
                                    .clicked()
                                {
                                    self.options.tools = !self.options.tools;
                                    result = self.options.save(&self.db)
                                }
                            });
                    });
                });
                if u.input(|i| !i.raw.hovered_files.is_empty()) {
                    let r = u.available_rect_before_wrap().shrink(5.);
                    let layer = c.layer_painter(LayerId::new(Order::Foreground, id.with("drop")));
                    layer.rect(
                        r,
                        12,
                        p.bg.gamma_multiply(0.90),
                        Stroke::new(2., p.ac),
                        StrokeKind::Inside,
                    );
                    layer.text(
                        r.center() - vec2(0., 27.),
                        Align2::CENTER_CENTER,
                        ic::IMAGE,
                        FontId::proportional(32.),
                        p.ac,
                    );
                    layer.text(
                        r.center() + vec2(0., 12.),
                        Align2::CENTER_CENTER,
                        "Добавить изображение",
                        bold(17.),
                        p.fg,
                    );
                    layer.text(
                        r.center() + vec2(0., 40.),
                        Align2::CENTER_CENTER,
                        "PNG, JPEG, WebP, BMP",
                        FontId::proportional(13.),
                        p.dim,
                    );
                }
                let w = u.available_width();
                let width = self.options.width.min((w - 32.).max(60.));
                self.tools.find.bar(u, id, &n.text, p, self.tools.busy());
                self.tools.keys(c, id);
                let mut change = false;
                u.add_space(7.);
                let mut column = u.available_rect_before_wrap();
                column.min.x += (w - width) * 0.5;
                column.max.x = column.min.x + width;
                u.scope_builder(UiBuilder::new().max_rect(column), |u| {
                    let h = (u.available_height() - if self.options.tools { 50. } else { 6. })
                        .max(100.);
                    ScrollArea::vertical()
                        .id_salt((id, "scroll"))
                        .auto_shrink([false, false])
                        .max_height(h)
                        .show(u, |u| {
                            change = markdown::edit(
                                u,
                                n,
                                id,
                                p,
                                self.options,
                                self.typing,
                                &mut self.tools,
                            );
                            self.typing = false;
                        });
                });
                let shown = self.options.tools;
                let hide = self.options.hide;
                change |= self.tools.bar(u, n, id, p, &mut self.options);
                if shown != self.options.tools || hide != self.options.hide {
                    result = self.options.save(&self.db)
                }
                if change {
                    n.stamp = now();
                    self.dirty = true
                }
                if self.info {
                    let words = n.text.split_whitespace().count();
                    Window::new("Статистика")
                        .collapsible(false)
                        .resizable(false)
                        .anchor(Align2::RIGHT_TOP, [-12., 53.])
                        .open(&mut self.info)
                        .show(c, |u| {
                            Grid::new("metrics").spacing([8., 8.]).show(u, |u| {
                                for (j, (v, t)) in [
                                    (words.to_string(), "слов"),
                                    (n.text.chars().count().to_string(), "символов"),
                                    (
                                        n.text
                                            .lines()
                                            .filter(|l| !l.trim().is_empty())
                                            .count()
                                            .to_string(),
                                        "абзацев",
                                    ),
                                    (format!("{} с", (words * 60).div_ceil(240)), "время чтения"),
                                ]
                                .iter()
                                .enumerate()
                                {
                                    Frame::new()
                                        .fill(mix(p.bg, p.fg, 7))
                                        .corner_radius(9)
                                        .inner_margin(12)
                                        .show(u, |u| {
                                            u.set_width(104.);
                                            u.vertical(|u| {
                                                u.label(RichText::new(v).font(bold(20.)));
                                                label(u, t, 12., p.dim);
                                            });
                                        });
                                    if j % 2 == 1 {
                                        u.end_row()
                                    }
                                }
                            });
                        });
                }
                match action {
                    1 => {
                        self.compact = false;
                        self.focus = false
                    }
                    2 => {
                        self.focus = false;
                        self.compact = true
                    }
                    3 => self.focus = true,
                    4 => c.copy_text(n.text.clone()),
                    5 => {
                        n.pin = !n.pin;
                        self.dirty = true
                    }
                    6 => {
                        n.state = if n.state == 0 { 1 } else { 0 };
                        self.dirty = true;
                        self.focus = false
                    }
                    7 if self.zone => self.page = Page::Reveal,
                    8 => {
                        if n.state == 2 {
                            self.page = Page::Delete
                        } else {
                            n.state = 2;
                            self.dirty = true;
                            self.focus = false
                        }
                    }
                    9 => self.page = Page::Themes,
                    _ => {}
                }
            });
        result
    }
}

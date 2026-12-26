use super::*;
use grid::GridEdit;
use markdown::{byte, selection, Span};
#[derive(Default)]
pub struct Tools {
    pub feedback: feedback::Feedback,
    owner: Option<Id>,
    pending: Option<usize>,
    kind: usize,
    range: Span,
    title: String,
    address: String,
    pub find: find::Find,
    pub media: media::Cache,
    pub range_selection: Option<(Id, (usize, usize), (usize, usize))>,
    pub document: Option<Id>,
    pub cell: Option<(Id, usize, usize, usize)>,
    error: String,
}
fn menu(
    u: &mut Ui,
    g: &str,
    name: &str,
    p: Palette,
    items: &[(usize, &str, &str, &str)],
) -> Option<usize> {
    let id = u.make_persistent_id(name);
    let open = u.memory(|m| m.is_popup_open(id));
    let (r, resp) = u.allocate_exact_size(
        vec2(if name == "Ещё" { 26. } else { 38. }, 28.),
        Sense::click(),
    );
    if open || resp.hovered() {
        u.painter().rect_filled(r, 6, mix(p.bg, p.fg, 17));
    }
    let col = if open { p.ac } else { p.fg };
    u.painter().text(
        r.center() - vec2(if name == "Ещё" { 0. } else { 6. }, 0.),
        Align2::CENTER_CENTER,
        g,
        FontId::proportional(18.),
        col,
    );
    if name != "Ещё" {
        u.painter().text(
            r.right_center() - vec2(6., 0.),
            Align2::CENTER_CENTER,
            ic::CARET_DOWN,
            FontId::proportional(10.),
            col,
        );
    }
    if resp.clicked() {
        u.memory_mut(|m| m.toggle_popup(id))
    }
    let resp = resp.on_hover_text(name);
    let mut act = None;
    popup_above_or_below_widget(
        u,
        id,
        &resp,
        AboveOrBelow::Above,
        PopupCloseBehavior::CloseOnClick,
        |u| {
            u.spacing_mut().item_spacing.y = 1.;
            for &(idx, glyph, label, key) in items {
                if idx == 19 || idx == 7 || idx == 99 || idx == 31 {
                    u.separator();
                }
                let (r, hit) = u.allocate_exact_size(
                    vec2(if idx >= 30 && idx <= 35 { 170. } else { 257. }, 27.),
                    Sense::click(),
                );
                if hit.hovered() {
                    u.painter().rect_filled(r, 5, p.sel);
                }
                let pos = r.left_center();
                if (30..=35).contains(&idx) {
                    u.painter().circle_filled(
                        pos + vec2(14., 0.),
                        5.,
                        rgb(markdown::HUES[idx - 30]),
                    );
                } else {
                    u.painter().text(
                        pos + vec2(14., 0.),
                        Align2::CENTER_CENTER,
                        glyph,
                        FontId::proportional(16.),
                        p.dim,
                    );
                }
                u.painter().text(
                    pos + vec2(31., 0.),
                    Align2::LEFT_CENTER,
                    label,
                    FontId::proportional(14.),
                    p.fg,
                );
                u.painter().text(
                    r.right_center() - vec2(7., 0.),
                    Align2::RIGHT_CENTER,
                    key,
                    FontId::proportional(12.),
                    p.dim,
                );
                if hit.clicked() {
                    act = Some(idx)
                }
            }
        },
    );
    act
}
impl Tools {
    pub fn busy(&self) -> bool {
        self.kind != 0
    }
    pub fn keys(&mut self, c: &Context, id: Id) {
        if self.busy()
            || !c.memory(|m| m.has_focus(id) || self.cell.is_some_and(|(cid, ..)| m.has_focus(cid)))
        {
            return;
        }
        use egui::Key as K;
        c.input_mut(|i| {
            i.events.retain(|e| {
                if let Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    modifiers: m,
                    ..
                } = e
                {
                    if m.ctrl && !m.shift && !m.alt {
                        if let Some((_, act)) = [
                            (K::B, 3),
                            (K::I, 4),
                            (K::U, 20),
                            (K::K, 40),
                            (K::Num1, 10),
                            (K::Num2, 11),
                            (K::Num3, 12),
                            (K::Num4, 13),
                            (K::Num5, 14),
                            (K::Num6, 15),
                        ]
                        .iter()
                        .find(|(k, _)| *k == physical_key.unwrap_or(*key))
                        {
                            self.pending = Some(*act);
                            return false;
                        }
                    }
                }
                true
            })
        });
    }
    pub fn begin(&mut self, kind: usize, id: Id, source: &str, span: Span) {
        let a = byte(source, span.start);
        let b = byte(source, span.end);
        *self = Self {
            owner: Some(id),
            kind,
            range: a..b,
            ..Default::default()
        };
        if let Some((start, end, caption, url)) = markdown::link_at(source, Some(a))
            .filter(|(l, r, _, _)| b <= *r && source[*l..].starts_with('!') == (kind == 42))
        {
            self.range = start..end;
            self.title = caption.into();
            self.address = url.into();
        } else {
            self.title = source[a..b].trim().replace('\n', " ")
        }
    }
    fn dialog(&mut self, c: &Context, n: &mut Note, id: Id, p: Palette) -> bool {
        if self.owner != Some(id) {
            *self = Default::default();
            return false;
        }
        let mut save = false;
        let mut cancel = false;
        let response = Modal::new(id.with("tools"))
            .frame(
                Frame::new()
                    .fill(p.bg)
                    .corner_radius(15)
                    .stroke(Stroke::new(1., p.line))
                    .inner_margin(18),
            )
            .show(c, |u| {
                {
                    u.set_width(362.);
                    u.vertical_centered(|u| {
                        u.label(
                            RichText::new(if self.kind == 42 {
                                "Ссылка на изображение"
                            } else {
                                "Редактировать ссылку"
                            })
                            .font(bold(16.)),
                        );
                    });
                    u.add_space(16.);
                    u.add(
                        TextEdit::singleline(&mut self.title)
                            .margin(Margin::same(9))
                            .desired_width(342.)
                            .hint_text("Заголовок"),
                    );
                    u.add_space(5.);
                    u.add(
                        TextEdit::singleline(&mut self.address)
                            .margin(Margin::same(9))
                            .desired_width(342.)
                            .hint_text(if self.kind == 42 {
                                "Путь к файлу или URL"
                            } else {
                                "Адрес"
                            }),
                    );
                    if self.kind == 42 {
                        label(u, "В заметке сохранится только ссылка на файл.", 13., p.dim);
                    }
                    save = c.input(|i| i.key_pressed(eg::Key::Enter));
                }
                if !self.error.is_empty() {
                    label(u, &self.error, 13., p.ac)
                }
                u.add_space(14.);
                u.with_layout(Layout::right_to_left(Align::Center), |u| {
                    save |= u
                        .add(
                            Button::new(
                                RichText::new("Готово")
                                    .font(bold(13.))
                                    .color(Color32::BLACK),
                            )
                            .fill(rgb(0xffbf4f))
                            .corner_radius(7)
                            .min_size(vec2(82., 30.)),
                        )
                        .clicked();
                    cancel = u.button("Отмена").clicked();
                });
            });
        if cancel || response.should_close() {
            *self = Default::default();
            return false;
        }
        if save {
            let r = self.range.clone();
            if n.text.get(r.clone()).is_none() {
                *self = Default::default();
                return false;
            }
            let insert = {
                let url = self.address.trim();
                if url.is_empty() || self.title.contains([']', '[']) {
                    self.error = "Проверьте адрес и скобки в заголовке".into();
                    return false;
                }
                let url = url.replace('(', "%28").replace(')', "%29");
                let title = if self.title.trim().is_empty() {
                    &url
                } else {
                    &self.title
                };
                format!("{}[{title}]({url})", if self.kind == 42 { "!" } else { "" })
            };
            let pos = n.text[..r.start].chars().count() + insert.chars().count();
            n.text.replace_range(r, &insert);
            markdown::cursor(c, id, pos..pos);
            *self = Default::default();
            return true;
        }
        false
    }
    pub fn bar(
        &mut self,
        u: &mut Ui,
        n: &mut Note,
        id: Id,
        p: Palette,
        opts: &mut Options,
    ) -> bool {
        let c = u.ctx().clone();
        let mut act = self.pending.take();
        if self.busy() {
            return self.dialog(&c, n, id, p);
        }
        if opts.tools {
            u.add_space(6.);
            u.horizontal(|u| {
                u.add_space(((u.available_width() - 355.) / 2.).max(0.));
                Frame::new()
                    .fill(mix(p.bg, p.fg, 7))
                    .stroke(Stroke::new(1., p.line))
                    .corner_radius(9)
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(u, |u| {
                        u.spacing_mut().item_spacing.x = 5.;
                        act = menu(
                            u,
                            ic::TEXT_H,
                            "Заголовки",
                            p,
                            &[
                                (10, ic::NUMBER_SQUARE_ONE, "Заголовок 1", "Ctrl+1"),
                                (11, ic::NUMBER_SQUARE_TWO, "Заголовок 2", "Ctrl+2"),
                                (12, ic::NUMBER_SQUARE_THREE, "Заголовок 3", "Ctrl+3"),
                                (13, ic::NUMBER_SQUARE_FOUR, "Заголовок 4", "Ctrl+4"),
                                (14, ic::NUMBER_SQUARE_FIVE, "Заголовок 5", "Ctrl+5"),
                                (15, ic::NUMBER_SQUARE_SIX, "Заголовок 6", "Ctrl+6"),
                            ],
                        )
                        .or(act);
                        if icon(u, ic::CHECK_SQUARE, "Задача", p.fg) {
                            act = Some(1)
                        }
                        act = menu(
                            u,
                            ic::LIST_BULLETS,
                            "Списки",
                            p,
                            &[
                                (2, ic::LIST_BULLETS, "Список", ""),
                                (16, ic::LIST_NUMBERS, "Упорядоченный список", ""),
                                (6, ic::QUOTES, "Блочная цитата", ""),
                                (1, ic::CHECK_SQUARE, "Список дел", ""),
                                (18, ic::CHECK, "Выполненная задача", ""),
                                (17, ic::NOTE, "Выноска", ""),
                                (19, ic::LINE_SEGMENT, "Разделитель", ""),
                            ],
                        )
                        .or(act);
                        if icon(u, ic::TEXT_B, "Жирный   Ctrl+B", p.fg) {
                            act = Some(3)
                        }
                        if icon(u, ic::TEXT_ITALIC, "Курсив   Ctrl+I", p.fg) {
                            act = Some(4)
                        }
                        act = menu(
                            u,
                            ic::HIGHLIGHTER,
                            "Маркер",
                            p,
                            &[
                                (30, "", "По умолчанию", ""),
                                (31, "", "Зелёный", ""),
                                (32, "", "Красный", ""),
                                (33, "", "Синий", ""),
                                (34, "", "Жёлтый", ""),
                                (35, "", "Фиолетовый", ""),
                            ],
                        )
                        .or(act);
                        if icon(u, ic::LINK, "Ссылка   Ctrl+K", p.fg) {
                            act = Some(40)
                        }
                        if icon(u, ic::TABLE, "Таблица", p.fg) {
                            act = Some(41)
                        }
                        if icon(u, ic::IMAGES, "Ссылка на изображение", p.fg) {
                            act = Some(42)
                        }
                        act = menu(
                            u,
                            ic::DOTS_THREE_VERTICAL,
                            "Ещё",
                            p,
                            &[
                                (20, ic::TEXT_UNDERLINE, "Подчёркивание", "Ctrl+U"),
                                (21, ic::TEXT_STRIKETHROUGH, "Зачёркивание", ""),
                                (22, ic::TEXT_SUPERSCRIPT, "Сноска", ""),
                                (8, ic::CODE, "Код", ""),
                                (7, ic::CODE_BLOCK, "Блок кода", ""),
                                (23, ic::MATH_OPERATIONS, "Формула", ""),
                                (24, ic::MATH_OPERATIONS, "Блок формул", ""),
                                (25, ic::NOTEBOOK, "Ссылка на Wiki", ""),
                                (9, ic::HASH, "Тег", ""),
                                (99, ic::EYE_SLASH, "Скрыть панель стилей", ""),
                            ],
                        )
                        .or(act);
                    });
            });
        }
        let Some(action) = act else { return false };
        if action == 99 {
            opts.tools = false;
            return false;
        }
        if let Some((cid, off, row, col)) = self.cell {
            if let Some((mut grid, range)) = GridEdit::detect(&n.text, off) {
                if let Some(text) = grid.cells.get_mut(row).and_then(|r| r.get_mut(col)) {
                    if matches!(action,3..=5|8|20..=21|30..=35) {
                        let new = markdown::wrap(text, selection(&c, cid, text), action);
                        n.text.replace_range(range, &grid.markdown());
                        markdown::cursor(&c, cid, new);
                        return true;
                    }
                    if action == 41 {
                        grid.row = row;
                        grid.op(1);
                        n.text.replace_range(range, &grid.markdown());
                        let table = grid::count(&n.text[..off]);
                        markdown::cursor(&c, grid::cell_id(id, table, row + 1, col), 0..0);
                        return true;
                    }
                    return false;
                }
            }
        }
        let span = selection(&c, id, &n.text);
        if action == 41 {
            let at = byte(&n.text, span.start);
            let end = byte(&n.text, span.end);
            if let Some((_, range)) = GridEdit::detect(&n.text, at) {
                let table = grid::count(&n.text[..range.start]);
                opts.hide = true;
                markdown::cursor(&c, grid::cell_id(id, table, 0, 0), 0..0);
                return false;
            }
            let mut grid = GridEdit::blank();
            grid.cells[1][0] = grid::clean(&n.text[at..end]);
            let table = grid::count(&n.text[..at]);
            let prefix = if at == 0 || n.text[..at].ends_with("\n\n") {
                ""
            } else if n.text[..at].ends_with('\n') {
                "\n"
            } else {
                "\n\n"
            };
            let insert = format!("{prefix}{}\n\n", grid.markdown());
            n.text.replace_range(at..end, &insert);
            opts.hide = true;
            markdown::cursor(&c, grid::cell_id(id, table, 0, 0), 0..9);
            return true;
        }
        if action >= 40 {
            self.begin(action, id, &n.text, span);
            c.request_repaint();
            return false;
        }
        let new = markdown::wrap(&mut n.text, span, action);
        markdown::cursor(&c, id, new);
        true
    }
}

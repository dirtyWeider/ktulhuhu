use super::*;
use markdown::Span;

#[derive(Default)]
pub struct Find {
    owner: Option<Id>,
    query: String,
    matches: Vec<Span>,
    active: usize,
    focus: bool,
    jump: bool,
}

pub fn occurrences(text: &str, query: &str) -> Vec<Span> {
    if query.is_empty() {
        return vec![];
    }
    // Keep original byte positions even when lowercasing changes UTF-8 length.
    let fold = |s: &str| {
        s.chars()
            .map(|ch| ch.to_lowercase().next().unwrap())
            .collect::<String>()
    };
    let norm = fold(text);
    let needle = fold(query);
    let mut positions = norm
        .char_indices()
        .map(|(i, _)| i)
        .zip(text.char_indices().map(|(i, _)| i))
        .chain([(norm.len(), text.len())])
        .peekable();
    let mut original = |n| {
        while positions.peek().is_some_and(|(i, _)| *i < n) {
            positions.next();
        }
        positions.peek().unwrap().1
    };
    norm.match_indices(&needle)
        .map(|(i, _)| original(i)..original(i + needle.len()))
        .collect()
}
pub fn shortcut(i: &InputState, global: bool) -> bool {
    i.events.iter().any(|e|matches!(e,Event::Key{key,physical_key,pressed:true,modifiers,..} if physical_key.unwrap_or(*key)==eg::Key::F&&modifiers.ctrl&&!modifiers.alt&&modifiers.shift==global))
}
impl Find {
    pub fn is_open(&self, id: Id) -> bool {
        self.owner == Some(id)
    }
    pub fn open(&mut self, id: Id) {
        if self.owner != Some(id) {
            *self = Default::default()
        }
        self.owner = Some(id);
        self.focus = true;
        self.jump = true;
    }
    pub fn bar(&mut self, u: &mut Ui, id: Id, text: &str, p: Palette, busy: bool) {
        if self.owner != Some(id) {
            *self = Default::default()
        }
        if busy {
            return;
        }
        if u.input(|i| shortcut(i, false)) {
            self.open(id)
        }
        if self.owner.is_none() {
            return;
        }
        let mut close = u.input(|i| i.key_pressed(eg::Key::Escape));
        u.add_space(4.);
        let (row, _) = u.allocate_exact_size(vec2(u.available_width(), 44.), Sense::hover());
        let mut panel = row;
        panel.min.x = panel.left().max(panel.right() - 420.);
        let compact = panel.width() < 340.;
        let y = panel.center().y;
        let x = panel.right() - 22.;
        let field_id = id.with("find-input");
        if self.focus {
            u.memory_mut(|m| m.request_focus(field_id));
            self.focus = false;
        }
        let enter =
            u.memory(|m| m.has_focus(field_id)) && u.input(|i| i.key_pressed(eg::Key::Enter));
        let bg = mix(p.bg, p.fg, 7);
        let painter = u.painter().clone();
        painter.rect_filled(
            panel.translate(vec2(0., 2.)),
            15,
            Color32::from_black_alpha(18),
        );
        painter.rect_filled(panel, 15, bg);
        let start = if compact {
            panel.left() + 12.
        } else {
            painter.text(
                pos2(panel.left() + 22., y),
                Align2::CENTER_CENTER,
                ic::MAGNIFYING_GLASS,
                FontId::proportional(19.),
                p.ac,
            );
            panel.left() + 40.
        };
        let badge_right = x - 91.;
        // Reserve room before handling input so even a long paste cannot cover the controls.
        let show_count = panel.width() >= 260.;
        let reserve = if !show_count {
            0.
        } else if text.len() < 1000 {
            94.
        } else {
            let digits = text.len().to_string().len();
            48. + digits as f32 * 16.
        };
        let end = badge_right - reserve;
        let field = Rect::from_min_max(pos2(start, y - 15.), pos2(end.max(start + 24.), y + 15.));
        let res = u
            .scope_builder(UiBuilder::new().max_rect(field), |u| {
                u.set_clip_rect(u.clip_rect().intersect(field));
                u.spacing_mut().interact_size.x = 0.;
                u.put(
                    field,
                    TextEdit::singleline(&mut self.query)
                        .id(field_id)
                        .frame(false)
                        .margin(Margin::ZERO)
                        .font(FontId::proportional(15.))
                        .vertical_align(Align::Center)
                        .hint_text(
                            RichText::new(if field.width() < 135. {
                                "Найти"
                            } else {
                                "Найти в заметке"
                            })
                            .color(p.dim),
                        ),
                )
            })
            .inner;
        painter.rect_stroke(
            panel,
            15,
            Stroke::new(
                1.,
                if res.has_focus() || enter {
                    mix(bg, p.ac, 48)
                } else {
                    p.line
                },
            ),
            StrokeKind::Inside,
        );
        if res.changed() {
            self.active = 0;
            self.jump = true;
        }
        self.matches = occurrences(text, &self.query);
        let len = self.matches.len();
        self.active = self.active.min(len.saturating_sub(1));
        let action = |cx: f32, glyph: &'static str, tip: &str, enabled: bool| {
            let rect = Rect::from_center_size(pos2(cx, y), Vec2::splat(30.));
            let hit = u.interact(
                rect,
                id.with(("find-action", glyph)),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let hovered = enabled && (hit.hovered() || hit.has_focus());
            if hovered {
                painter.rect_filled(
                    rect,
                    9,
                    mix(
                        bg,
                        p.ac,
                        if hit.is_pointer_button_down_on() {
                            30
                        } else {
                            17
                        },
                    ),
                );
            }
            let color = if !enabled {
                mix(bg, p.fg, 29)
            } else if hovered {
                p.ac
            } else {
                p.fg
            };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                FontId::proportional(17.),
                color,
            );
            enabled
                && hit
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .on_hover_text(tip)
                    .clicked()
        };
        let prev = action(
            x - 71.,
            ic::CARET_UP,
            "Предыдущее совпадение   Shift+Enter",
            len > 1,
        );
        let next = action(
            x - 39.,
            ic::CARET_DOWN,
            "Следующее совпадение   Enter",
            len > 1,
        );
        painter.vline(
            x - 19.5,
            y - 9. ..=y + 9.,
            Stroke::new(1., mix(bg, p.fg, 16)),
        );
        close |= action(x, ic::X, "Закрыть поиск   Esc", true);
        if enter || prev || next {
            if len > 0 {
                let back = prev || (enter && u.input(|i| i.modifiers.shift));
                self.active = (self.active + if back { len - 1 } else { 1 }) % len;
                self.jump = true;
            }
            res.request_focus();
        }
        if show_count && !self.query.is_empty() {
            let caption = if len == 0 {
                "Не найдено".into()
            } else {
                format!("{} из {}", self.active + 1, len)
            };
            let color = if len == 0 { p.dim } else { p.ac };
            let galley = painter.layout_no_wrap(caption, bold(12.), color);
            let pill = Rect::from_center_size(
                pos2(badge_right - galley.size().x / 2. - 8., y),
                vec2(galley.size().x + 16., 23.),
            );
            painter.rect_filled(pill, 10, mix(bg, color, 13));
            painter.galley(pill.center() - galley.size() * 0.5, galley, color);
        }
        if close {
            *self = Default::default();
            u.memory_mut(|m| m.request_focus(id));
        }
    }
    pub fn paint(
        &mut self,
        u: &Ui,
        row: &egui::epaint::text::Row,
        origin: Vec2,
        base: usize,
        accent: Color32,
    ) {
        if self.matches.is_empty() {
            return;
        }
        let start = self.matches.partition_point(|m| m.end <= base);
        let mut n = base;
        let mut index = start;
        let mut first = None;
        for (col, g) in row.glyphs.iter().enumerate() {
            let Some(m) = self.matches.get(index) else {
                break;
            };
            let end = n + g.chr.len_utf8();
            if n >= m.start && n < m.end {
                let left = *first.get_or_insert(col);
                if end >= m.end || col + 1 == row.glyphs.len() {
                    let r = row.rect.translate(origin);
                    let rect = Rect::from_min_max(
                        pos2(origin.x + row.x_offset(left), r.top()),
                        pos2(origin.x + row.x_offset(col + 1), r.bottom()),
                    );
                    if self.jump && index == self.active {
                        u.scroll_to_rect(rect, Some(Align::Center));
                        self.jump = false;
                    }
                    let active = index == self.active;
                    u.painter().rect_filled(
                        rect,
                        4,
                        accent.gamma_multiply(if active { 0.37 } else { 0.16 }),
                    );
                    if active {
                        u.painter().rect_stroke(
                            rect,
                            4,
                            Stroke::new(1., accent.gamma_multiply(0.75)),
                            StrokeKind::Inside,
                        );
                    }
                    first = None;
                }
            }
            n = end;
            if n >= m.end {
                index += 1;
            }
        }
    }
}

#[test]
fn keyboard_search() {
    let ctx = Context::default();
    fonts(&ctx);
    let mut find = Find::default();
    let frame = |f: &mut Find, events: Vec<Event>| {
        let _ = ctx.run(
            RawInput {
                modifiers: match events.first() {
                    Some(Event::Key { modifiers, .. }) => *modifiers,
                    _ => Modifiers::NONE,
                },
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(318., 300.))),
                events,
                ..Default::default()
            },
            |c| {
                let p = palette(c, 9);
                CentralPanel::default().show(c, |u| {
                    f.bar(u, Id::new("test"), "СЛОВО и слово и слово", p, false)
                });
            },
        );
    };
    let key = |key, modifiers| Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    };
    frame(&mut find, vec![key(eg::Key::F, Modifiers::CTRL)]);
    frame(&mut find, vec![Event::Text("слово".into())]);
    assert_eq!(find.matches.len(), 3);
    frame(&mut find, vec![key(eg::Key::Enter, Modifiers::NONE)]);
    assert_eq!(find.active, 1);
    frame(&mut find, vec![key(eg::Key::Enter, Modifiers::SHIFT)]);
    assert_eq!(find.active, 0);
    frame(&mut find, vec![key(eg::Key::Enter, Modifiers::SHIFT)]);
    assert_eq!(find.active, 2);
    frame(&mut find, vec![key(eg::Key::Enter, Modifiers::NONE)]);
    assert_eq!(find.active, 0);
    frame(
        &mut find,
        vec![Event::Paste("очень длинный запрос".repeat(10))],
    );
    assert!(find.matches.is_empty());
    frame(&mut find, vec![key(eg::Key::Escape, Modifiers::NONE)]);
    assert!(find.owner.is_none());
}

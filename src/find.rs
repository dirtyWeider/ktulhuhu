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
        u.horizontal(|u| {
            u.add_space((u.available_width() - 410.).max(0.));
            let res = u.add(
                TextEdit::singleline(&mut self.query)
                    .desired_width((u.available_width() - 160.).clamp(75., 240.))
                    .hint_text("Найти в заметке")
                    .margin(Margin::same(6)),
            );
            if self.focus {
                res.request_focus();
                self.focus = false
            }
            if res.changed() {
                self.active = 0;
                self.jump = true
            }
            self.matches = occurrences(text, &self.query);
            let len = self.matches.len();
            self.active = self.active.min(len.saturating_sub(1));
            label(
                u,
                &format!("{} / {}", if len == 0 { 0 } else { self.active + 1 }, len),
                13.,
                p.dim,
            );
            let enter = res.lost_focus() && u.input(|i| i.key_pressed(eg::Key::Enter));
            let prev = icon(u, ic::CARET_UP, "Назад   Shift+Enter", p.ac)
                || enter && u.input(|i| i.modifiers.shift);
            if icon(u, ic::CARET_DOWN, "Далее   Enter", p.ac) || prev || enter {
                if len > 0 {
                    self.active = (self.active + if prev { len - 1 } else { 1 }) % len;
                    self.jump = true
                }
                res.request_focus();
            }
            close |= icon(u, ic::X, "Закрыть   Esc", p.dim);
        });
        if close {
            *self = Default::default();
            u.memory_mut(|m| m.request_focus(id));
        }
    }
    pub fn paint(&mut self, u: &Ui, row: &egui::epaint::text::Row, origin: Vec2, base: usize) {
        if self.matches.is_empty() {
            return;
        }
        let start = self.matches.partition_point(|m| m.end <= base);
        let mut n = base;
        let mut index = start;
        for (col, g) in row.glyphs.iter().enumerate() {
            let Some(m) = self.matches.get(index) else {
                break;
            };
            if n >= m.start && n < m.end {
                let r = row.rect.translate(origin);
                let rect = Rect::from_min_max(
                    pos2(origin.x + row.x_offset(col), r.top()),
                    pos2(origin.x + row.x_offset(col + 1), r.bottom()),
                );
                if self.jump && index == self.active {
                    u.scroll_to_rect(rect, Some(Align::Center));
                    self.jump = false
                }
                u.painter().rect_filled(
                    rect,
                    0,
                    Color32::from_rgba_unmultiplied(
                        255,
                        176,
                        35,
                        if index == self.active { 115 } else { 55 },
                    ),
                );
            }
            n += g.chr.len_utf8();
            if n >= m.end {
                index += 1
            }
        }
    }
}

#[test]
fn keyboard_search() {
    let ctx = Context::default();
    let mut find = Find::default();
    let frame = |f: &mut Find, events: Vec<Event>| {
        let _ = ctx.run(
            RawInput {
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
    frame(&mut find, vec![key(eg::Key::Escape, Modifiers::NONE)]);
    assert!(find.owner.is_none());
}

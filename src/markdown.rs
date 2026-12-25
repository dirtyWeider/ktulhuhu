use super::*;
use egui::text::{CCursor, CCursorRange, LayoutJob};
pub const HUES: [u32; 6] = [0x76bdaf, 0x52cf7b, 0xf55c67, 0x5bafff, 0xffc448, 0xb880f3];
pub const MARKS: [&str; 6] = ["==", "==g:", "==r:", "==b:", "==y:", "==p:"];
pub fn plain(t: &str) -> String {
    let mut s = t.trim_start_matches(['#', '>', ' ']).to_string();
    for m in MARKS
        .iter()
        .rev()
        .chain(["**", "~~", "__", "`", "*", "[[", "]]"].iter())
    {
        s = s.replace(m, "")
    }
    while let Some((a, b, label, _)) = link_at(&s, None) {
        let label = label.to_owned();
        s.replace_range(a..b, &label)
    }
    s
}
pub fn link_at(s: &str, at: Option<usize>) -> Option<(usize, usize, &str, &str)> {
    for (i, _) in s.match_indices("](") {
        let Some(a) = s[..i].rfind('[') else { continue };
        let Some(len) = s[i + 2..].find(')') else {
            continue;
        };
        let b = i + 3 + len;
        let start = if s[..a].ends_with('!') { a - 1 } else { a };
        if !s[start..b].contains('\n') && at.is_none_or(|v| v >= start && v <= b) {
            return Some((start, b, &s[a + 1..i], &s[i + 2..b - 1]));
        }
    }
    None
}
pub fn snippet(s: &str) -> String {
    let mut code = false;
    for (i, l) in s.lines().enumerate() {
        let t = l.trim();
        if t.starts_with("```") {
            code = !code;
            continue;
        }
        if i == 0 || t.is_empty() {
            continue;
        }
        if code {
            return t.into();
        }
        let t = plain(t);
        if !t.is_empty() {
            return t;
        }
    }
    String::new()
}
pub fn job(s: &str, p: Palette, w: f32, o: Options) -> LayoutJob {
    let mut j = LayoutJob::default();
    j.wrap.max_width = w;
    let mut code = false;
    let mut strong = false;
    let mut italic = false;
    let mut under = false;
    let mut strike = false;
    let mut mark = None;
    let tables = if o.hide {
        grid::rows(s)
    } else {
        Default::default()
    };
    let mut at = 0;
    for (i, l) in s.split_inclusive('\n').enumerate() {
        let fence = l.trim_start().starts_with("```");
        let hashes = l.bytes().take_while(|b| *b == b'#').count();
        let h = (1..=6).contains(&hashes) && l.as_bytes().get(hashes) == Some(&b' ');
        at += l.len();
        if let Some((_, _, idx)) = tables.get(&(at - l.len())) {
            j.append(
                l,
                0.,
                TextFormat {
                    font_id: FontId::proportional(0.1),
                    line_height: Some(if *idx == 1 { 1. } else { o.size + 19. }),
                    color: Color32::TRANSPARENT,
                    ..Default::default()
                },
            );
            continue;
        }
        let next = &s[at..];
        let pair_tail = next
            .splitn(4, '\n')
            .take(3)
            .take_while(|l| !l.trim_start().starts_with("```"))
            .collect::<Vec<_>>()
            .join("\n");
        let big = (i == 0 && !l.starts_with("- [") && !l.starts_with("> ") && !l.starts_with("- "))
            || l.starts_with("# ");
        let size = o.size;
        let height = size * o.spacing;
        let mut add = |t: &str,
                       indent: f32,
                       font: FontId,
                       color: Color32,
                       lh: f32,
                       bg: Color32,
                       italics: bool| {
            j.append(
                t,
                indent,
                TextFormat {
                    font_id: font,
                    color,
                    line_height: Some(lh),
                    background: bg,
                    italics,
                    ..Default::default()
                },
            )
        };
        let clear = Color32::TRANSPARENT;
        if fence || code {
            strong = false;
            italic = false;
            mark = None;
            strike = false;
            under = false;
            if fence {
                code = !code
            }
            if !fence {
                drop(add);
                syntax::line(&mut j, l, p, o);
                continue;
            }
            if fence && o.hide && (!code || l.ends_with('\n')) {
                add(l, 0., FontId::monospace(1.), clear, 16., clear, false)
            } else {
                add(
                    l,
                    if o.hide { 13. } else { 0. },
                    FontId::monospace(o.code),
                    if fence { p.dim } else { p.fg },
                    height.max(o.code + 3.),
                    clear,
                    false,
                )
            }
            continue;
        }
        if o.hide && l.trim() == "---" {
            add(l, 0., FontId::proportional(1.), clear, height, clear, false);
            continue;
        }
        let quote = l.starts_with("> ");
        let mut text = l;
        if o.hide && (l.starts_with("- [ ] ") || l.starts_with("- [x] ")) {
            add(
                &l[..6],
                20.,
                FontId::proportional(1.),
                clear,
                1.,
                clear,
                false,
            );
            text = &l[6..];
        } else if o.hide && (h || quote) {
            let start = l.find(' ').unwrap() + 1;
            add(
                &l[..start],
                if quote { 18. } else { 0. },
                FontId::proportional(1.),
                clear,
                1.,
                clear,
                false,
            );
            text = &l[start..];
        }
        let sz = if h {
            size + [0., 13., 9., 6., 4., 2., 0.][hashes]
        } else if big {
            size + 13.
        } else if h {
            size + 3.
        } else {
            size
        };
        let lh = if h || big {
            sz * 1.35
        } else if l.trim().is_empty() {
            height * 0.72
        } else {
            height
        };
        let mut mono = false;
        drop(add);
        while !text.is_empty() {
            if o.hide && !mono && (text.starts_with('[') || text.starts_with("![")) {
                if let Some((0, b, caption, _)) = link_at(text, Some(0)) {
                    let begin = if text.starts_with('!') { 2 } else { 1 };
                    let hidden = TextFormat {
                        font_id: FontId::proportional(0.1),
                        color: clear,
                        line_height: Some(lh),
                        ..Default::default()
                    };
                    j.append(&text[..begin], 0., hidden.clone());
                    j.append(
                        caption,
                        0.,
                        TextFormat {
                            font_id: FontId::proportional(sz),
                            color: p.ac,
                            underline: Stroke::new(1., p.ac),
                            line_height: Some(lh),
                            ..Default::default()
                        },
                    );
                    j.append(&text[begin + caption.len()..b], 0., hidden);
                    text = &text[b..];
                    continue;
                }
            }
            let token = ["**", "==", "`", "*", "__", "~~"]
                .into_iter()
                .find(|t| text.starts_with(t) && (!mono || *t == "`"));
            if let Some(t) = token {
                let active = match t {
                    "**" => strong,
                    "==" => mark.is_some(),
                    "`" => mono,
                    "__" => under,
                    "~~" => strike,
                    _ => italic,
                };
                let other = &text[t.len()..];
                if active || other.contains(t) || (t != "`" && pair_tail.contains(t)) {
                    let mut len = t.len();
                    match t {
                        "**" => strong = !strong,
                        "__" => under = !under,
                        "~~" => strike = !strike,
                        "`" => mono = !mono,
                        "==" => {
                            if active {
                                mark = None
                            } else {
                                let idx = (1..6).find(|&i| text.starts_with(MARKS[i])).unwrap_or(0);
                                len = MARKS[idx].len();
                                mark = Some(idx)
                            }
                        }
                        _ => italic = !italic,
                    }
                    j.append(
                        &text[..len],
                        0.,
                        TextFormat {
                            font_id: FontId::proportional(if o.hide { 0.1 } else { size }),
                            color: if o.hide { clear } else { p.dim },
                            line_height: Some(lh),
                            ..Default::default()
                        },
                    );
                    text = &text[len..];
                    continue;
                }
            }
            let len = text
                .char_indices()
                .skip(1)
                .find(|(_, ch)| matches!(ch, '*' | '=' | '`' | '~' | '_' | '[' | '!'))
                .map_or(text.len(), |(i, _)| i);
            let chunk = &text[..len];
            for word in chunk.split_inclusive(char::is_whitespace) {
                let tag = word.starts_with('#') && word.trim().len() > 1 && !h && !mono;
                let font = if mono {
                    FontId::monospace(o.code)
                } else if strong || h || big {
                    bold(sz)
                } else {
                    FontId::proportional(sz)
                };
                let bg = if let Some(index) = mark {
                    mix(p.bg, rgb(HUES[index]), 42)
                } else if mono {
                    mix(p.bg, p.fg, 10)
                } else {
                    clear
                };
                let col = if tag && o.hide {
                    Color32::WHITE
                } else if tag || word.starts_with("http") {
                    p.ac
                } else {
                    p.fg
                };
                j.append(
                    word,
                    if tag { 9. } else { 0. },
                    TextFormat {
                        font_id: font,
                        color: col,
                        line_height: Some(lh),
                        background: bg,
                        italics: italic,
                        underline: if under {
                            Stroke::new(1., col)
                        } else {
                            Stroke::NONE
                        },
                        strikethrough: if strike {
                            Stroke::new(1., col)
                        } else {
                            Stroke::NONE
                        },
                        ..Default::default()
                    },
                );
            }
            text = &text[len..];
        }
    }
    j
}
pub fn edit(
    u: &mut Ui,
    n: &mut Note,
    id: Id,
    p: Palette,
    o: Options,
    typing: bool,
    tools: &mut tools::Tools,
) -> bool {
    let painter = u.painter().clone();
    let back = painter.add(Shape::Noop);
    if !tools.busy()
        && o.hide
        && u.memory(|m| m.has_focus(id))
        && u.input(|i| i.key_pressed(egui::Key::Enter) && !i.modifiers.shift)
    {
        let sel = selection(u.ctx(), id, &n.text);
        if sel.is_empty() {
            let pos = byte(&n.text, sel.start);
            let before = &n.text[..pos];
            let after = &n.text[pos..];
            if before
                .lines()
                .filter(|l| l.trim_start().starts_with("```"))
                .count()
                % 2
                == 0
            {
                let line = before.rsplit('\n').next().unwrap_or("");
                if after.is_empty() || after.starts_with('\n') {
                    if let Some((width, prefix)) = continuation(line) {
                        if line.len() == width {
                            let start = sel.start - width;
                            cursor(u.ctx(), id, start..sel.start);
                            u.input_mut(|i| {
                                for ev in &mut i.events {
                                    if matches!(
                                        ev,
                                        Event::Key {
                                            key: egui::Key::Enter,
                                            pressed: true,
                                            ..
                                        }
                                    ) {
                                        *ev = Event::Key {
                                            key: egui::Key::Backspace,
                                            physical_key: None,
                                            pressed: true,
                                            repeat: false,
                                            modifiers: Modifiers::NONE,
                                        }
                                    }
                                }
                            });
                        } else {
                            u.input_mut(|i| {
                                for ev in &mut i.events {
                                    if matches!(
                                        ev,
                                        Event::Key {
                                            key: egui::Key::Enter,
                                            pressed: true,
                                            ..
                                        }
                                    ) {
                                        *ev = Event::Text(format!("\n{prefix}"))
                                    }
                                }
                            });
                        }
                    }
                }
                for suffix in ["**", "~~", "__", "==", "*", "`"] {
                    if after.starts_with(suffix)
                        && before.rsplit('\n').next().unwrap_or("").contains(suffix)
                    {
                        let at = sel.start + suffix.len();
                        cursor(u.ctx(), id, at..at);
                        break;
                    }
                }
            }
        }
    }
    let mut lay = |u: &Ui, t: &str, w: f32| u.fonts(|f| f.layout_job(job(t, p, w, o)));
    let out = TextEdit::multiline(&mut n.text)
        .id(id)
        .frame(false)
        .desired_width(f32::INFINITY)
        .desired_rows(18)
        .font(FontId::proportional(o.size))
        .hint_text("Заголовок")
        .layouter(&mut lay)
        .show(u);
    if typing {
        if n.text.starts_with("\n\n#") {
            let mut st = out.state.clone();
            st.cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(0))));
            st.store(u.ctx(), id);
        }
        out.response.request_focus()
    }
    if out.response.clicked() && u.input(|i| i.modifiers.ctrl) {
        if let Some(pointer) = out.response.interact_pointer_pos() {
            let idx = out
                .galley
                .cursor_from_pos(pointer - out.galley_pos)
                .ccursor
                .index;
            let pos = byte(&n.text, idx);
            if let Some((a, _, _, url)) = link_at(&n.text, Some(pos)) {
                if (url.starts_with("https://") || url.starts_with("http://"))
                    && !url.chars().any(|v| v.is_whitespace() || v.is_control())
                    && n.text[..a]
                        .lines()
                        .filter(|l| l.trim_start().starts_with("```"))
                        .count()
                        % 2
                        == 0
                {
                    u.ctx().open_url(OpenUrl::new_tab(url))
                }
            }
        }
    }
    let tables = if o.hide {
        grid::rows(&n.text)
    } else {
        Default::default()
    };
    let mut bg = vec![];
    let offset = out.galley_pos.to_vec2();
    let mut code = false;
    let mut start = 0.;
    let mut first = true;
    let mut fence = false;
    let mut bottom = 0.;
    let mut off = 0;
    let mut toggle = None;
    let mut copy = vec![];
    let mut source = String::new();
    let left = out.galley_pos.x;
    let right = out.response.rect.right() - 3.;
    let block = |a, b| {
        Shape::rect_filled(
            Rect::from_min_max(pos2(left, a + 2.), pos2(right, b - 2.)),
            5,
            mix(p.bg, p.fg, 6),
        )
    };
    for row in &out.galley.rows {
        let line: String = row.glyphs.iter().map(|g| g.chr).collect();
        let r = row.rect.translate(offset);
        if let Some((cells, align, idx)) = tables.get(&off) {
            if !cells.is_empty() && r.intersects(painter.clip_rect()) {
                let w = (right - left) / cells.len() as f32;
                for (j, cell) in cells.iter().enumerate() {
                    let rect = Rect::from_min_size(
                        pos2(left + w * j as f32, r.top()),
                        vec2(w, r.height()),
                    );
                    painter.rect(
                        rect,
                        0,
                        if *idx == 0 {
                            mix(p.bg, p.fg, 8)
                        } else {
                            mix(p.bg, p.fg, 2)
                        },
                        Stroke::new(0.75, p.line),
                        StrokeKind::Inside,
                    );
                    if w > 16. {
                        let (x, anchor) = match align[j] {
                            1 => (rect.center().x, Align2::CENTER_CENTER),
                            2 => (rect.right() - 8., Align2::RIGHT_CENTER),
                            _ => (rect.left() + 8., Align2::LEFT_CENTER),
                        };
                        painter
                            .with_clip_rect(rect.intersect(painter.clip_rect()))
                            .text(
                                pos2(x, rect.center().y),
                                anchor,
                                cell,
                                if *idx == 0 {
                                    bold(o.size)
                                } else {
                                    FontId::proportional(o.size)
                                },
                                p.fg,
                            );
                    }
                    if u.interact(rect, id.with((off, j)), Sense::click())
                        .on_hover_text("Редактировать таблицу")
                        .clicked()
                    {
                        let at = n.text[..off].chars().count();
                        tools.begin(41, id, &n.text, at..at);
                    }
                }
            }
            off += line.len() + usize::from(row.ends_with_newline);
            first = row.ends_with_newline;
            continue;
        }
        bottom = r.bottom();
        if first {
            fence = line.trim_start().starts_with("```");
        }
        if fence && first {
            if code {
                bg.push(block(start, bottom));
                copy.push((start, std::mem::take(&mut source)));
            } else {
                start = r.top()
            }
            code = !code
        } else if code && !fence {
            source.push_str(&line);
            if row.ends_with_newline {
                source.push('\n')
            }
        } else if !fence && o.hide {
            if first && (line.starts_with("- [ ] ") || line.starts_with("- [x] ")) {
                let checked = line.starts_with("- [x]");
                let rect = Rect::from_center_size(pos2(left + 9., r.center().y), vec2(20., 20.));
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    if checked {
                        ic::CHECK_SQUARE
                    } else {
                        ic::SQUARE
                    },
                    FontId::proportional(19.),
                    p.ac,
                );
                if u.interact(rect, id.with(("task", off)), Sense::click())
                    .clicked()
                {
                    toggle = Some((off + 3, checked));
                }
            }
            if line.trim() == "---" {
                bg.push(Shape::line_segment(
                    [pos2(left, r.center().y), pos2(right, r.center().y)],
                    Stroke::new(1., p.line),
                ))
            }
            if line.starts_with("> ") {
                bg.push(Shape::rect_filled(
                    Rect::from_min_size(pos2(left, r.top()), vec2(4., r.height())),
                    2,
                    rgb(0xfab94b),
                ))
            }
            let mut k = 0;
            while k < row.glyphs.len() {
                let g = &row.glyphs[k];
                if g.chr == '#'
                    && (k == 0 || row.glyphs[k - 1].chr.is_whitespace())
                    && row
                        .glyphs
                        .get(k + 1)
                        .is_some_and(|g| g.chr.is_alphanumeric())
                {
                    let a = k;
                    while k < row.glyphs.len() && !row.glyphs[k].chr.is_whitespace() {
                        k += 1
                    }
                    let x = left + row.x_offset(a);
                    let end = left + row.x_offset(k);
                    bg.push(Shape::rect_filled(
                        Rect::from_min_max(
                            pos2(x - 6., r.top() + 1.),
                            pos2(end + 6., r.bottom() - 1.),
                        ),
                        13,
                        rgb(0x7051b6),
                    ));
                } else {
                    k += 1
                }
            }
        }
        off += line.len() + usize::from(row.ends_with_newline);
        first = row.ends_with_newline;
    }
    if code {
        bg.push(block(start, bottom));
        copy.push((start, source))
    }
    painter.set(back, Shape::Vec(bg));
    for (i, (y, src)) in copy.into_iter().enumerate() {
        let r = Rect::from_min_size(pos2(right - 30., y + 2.), vec2(28., 19.));
        if painter.clip_rect().intersects(r) {
            let res = u
                .interact(r, id.with(("copy", i)), Sense::click())
                .on_hover_text("Скопировать код");
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                ic::COPY,
                FontId::proportional(14.),
                if res.hovered() { p.ac } else { p.dim },
            );
            if res.clicked() {
                u.ctx()
                    .copy_text(src.strip_suffix('\n').unwrap_or(&src).to_string())
            }
        }
    }
    if let Some((pos, checked)) = toggle {
        if matches!(n.text.get(pos..pos + 1), Some("x" | " ")) {
            n.text
                .replace_range(pos..pos + 1, if checked { " " } else { "x" });
            return true;
        }
    }
    out.response.changed()
}
pub type Span = std::ops::Range<usize>;
pub fn byte(s: &str, i: usize) -> usize {
    s.char_indices().nth(i).map_or(s.len(), |(pos, _)| pos)
}
pub fn selection(c: &Context, id: Id, s: &str) -> Span {
    let end = s.chars().count();
    TextEdit::load_state(c, id)
        .and_then(|st| st.cursor.char_range())
        .map_or(end..end, |r| {
            r.primary.index.min(r.secondary.index).min(end)
                ..r.primary.index.max(r.secondary.index).min(end)
        })
}
pub fn cursor(c: &Context, id: Id, new: Span) {
    let mut st = TextEdit::load_state(c, id).unwrap_or_default();
    st.cursor.set_char_range(Some(CCursorRange::two(
        CCursor::new(new.start),
        CCursor::new(new.end),
    )));
    st.store(c, id);
    c.memory_mut(|m| m.request_focus(id));
    c.request_repaint()
}
pub fn wrap(s: &mut String, range: Span, action: usize) -> Span {
    let a = byte(s, range.start);
    let b = byte(s, range.end);
    if action == 19 {
        let insert = if a == 0 || s[..a].ends_with('\n') {
            "---\n"
        } else {
            "\n---\n"
        };
        s.insert_str(a, insert);
        let pos = range.start + insert.len();
        return pos..pos;
    }
    if (10..16).contains(&action) || matches!(action, 0 | 1 | 2 | 6 | 16 | 17 | 18) {
        let start = s[..a].rfind('\n').map_or(0, |x| x + 1);
        let end = if b > a && s[..b].ends_with('\n') {
            b - 1
        } else {
            b + s[b..].find('\n').unwrap_or(s.len() - b)
        };
        let mut output = String::new();
        for (i, line) in s[start..end].split('\n').enumerate() {
            if i > 0 {
                output.push('\n')
            }
            let prefix = match action {
                1 => "- [ ] ".into(),
                2 => "- ".into(),
                6 => "> ".into(),
                16 => format!("{}. ", i + 1),
                17 => "> [!NOTE] ".into(),
                18 => "- [x] ".into(),
                0 => "## ".into(),
                _ => format!("{} ", "#".repeat(action - 9)),
            };
            let mut clean = line;
            if let Some((part, rest)) = line.split_once(' ') {
                if (!part.is_empty() && part.len() <= 6 && part.chars().all(|c| c == '#'))
                    || part == ">"
                    || part == "-"
                    || part
                        .strip_suffix('.')
                        .is_some_and(|x| x.parse::<usize>().is_ok())
                {
                    clean = rest;
                    for v in ["[ ] ", "[x] ", "[!NOTE] "] {
                        if let Some(r) = clean.strip_prefix(v) {
                            clean = r;
                            break;
                        }
                    }
                }
            }
            if !line.starts_with(&prefix) {
                output.push_str(&prefix)
            }
            output.push_str(clean);
        }
        let pos = s[..start].chars().count() + output.chars().count();
        s.replace_range(start..end, &output);
        return pos..pos;
    }
    let (pre, post, placeholder) = match action {
        3 => ("**", "**", "Текст"),
        4 => ("*", "*", "Текст"),
        5 => ("==", "==", "Текст"),
        7 => ("```\n", "\n```\n", "код"),
        8 => ("`", "`", "код"),
        9 => ("#", "", "тег"),
        19 => ("---\n", "", ""),
        20 => ("__", "__", "Текст"),
        21 => ("~~", "~~", "Текст"),
        22 => ("[^", "]", "1"),
        23 => ("$", "$", "x"),
        24 => ("$$\n", "\n$$\n", "x"),
        25 => ("[[", "]]", "Название"),
        30..=35 => (MARKS[action - 30], "==", "Текст"),
        _ => return range,
    };
    let b = a + s[a..b].trim_end_matches(['\n', '\r']).len();
    let block = matches!(action, 7 | 19 | 24);
    let initial = s[..a].chars().count();
    if !block && !post.is_empty() {
        let prev = if post == "==" {
            MARKS
                .iter()
                .rev()
                .find(|&&x| s[..a].ends_with(x))
                .copied()
                .unwrap_or(pre)
        } else {
            pre
        };
        if s[..a].ends_with(prev) && s[b..].starts_with(post) {
            let head = initial - prev.chars().count();
            let selected = s[a..b].to_owned();
            let count = selected.chars().count();
            if prev == pre {
                s.replace_range(a - prev.len()..b + post.len(), &selected);
                return head..head + count;
            }
            s.replace_range(a - prev.len()..a, pre);
            let pos = head + pre.chars().count();
            return pos..pos + count;
        }
        if b - a >= pre.len() + post.len() && s[a..b].starts_with(pre) && s[a..b].ends_with(post) {
            let selected = s[a + pre.len()..b - post.len()].to_owned();
            s.replace_range(a..b, &selected);
            return initial..initial + selected.chars().count();
        }
    }
    let leading = if block && a > 0 && !s[..a].ends_with('\n') {
        "\n"
    } else {
        ""
    };
    let body = if a == b {
        placeholder.to_owned()
    } else {
        s[a..b].to_string()
    };
    let start = initial + leading.len() + pre.chars().count();
    let len = body.chars().count();
    s.replace_range(a..b, &format!("{leading}{pre}{body}{post}"));
    start..start + len
}

pub fn continuation(line: &str) -> Option<(usize, String)> {
    for prefix in ["- [ ] ", "- [x] ", "- ", "> "] {
        if line.starts_with(prefix) {
            return Some((prefix.len(), prefix.replace("[x]", "[ ]")));
        }
    }
    let (number, _) = line.split_once(". ")?;
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((
        number.len() + 2,
        format!("{}. ", number.parse::<usize>().ok()?.checked_add(1)?),
    ))
}

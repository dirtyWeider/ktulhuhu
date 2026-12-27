use super::*;
use egui::text::{CCursor, CCursorRange, LayoutJob};
pub const HUES: [u32; 6] = [0x76bdaf, 0x52cf7b, 0xf55c67, 0x5bafff, 0xffc448, 0xb880f3];
pub const MARKS: [&str; 6] = ["==", "==g:", "==r:", "==b:", "==y:", "==p:"];
pub fn plain(t: &str) -> String {
    let mut s = t.trim_start_matches(['#', '>', ' ']).to_string();
    s.retain(|c| !matches!(c, '\u{fe0e}' | '\u{fe0f}' | '\u{200d}'));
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
        let mut depth = 0;
        let Some(len) = s[i + 2..].split('\n').next()?.find(|ch| match ch {
            '(' => {
                depth += 1;
                false
            }
            ')' if depth > 0 => {
                depth -= 1;
                false
            }
            ')' => true,
            _ => false,
        }) else {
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
#[cfg(test)]
pub fn job(s: &str, p: Palette, w: f32, o: Options) -> LayoutJob {
    layout(s, p, w, o, None, None)
}
pub fn cell(s: &str, p: Palette, w: f32, o: Options, header: bool) -> LayoutJob {
    layout(s, p, w, o, Some(header), None)
}
fn layout(
    s: &str,
    p: Palette,
    w: f32,
    o: Options,
    cell: Option<bool>,
    doc: Option<(&egui::text::Fonts, &media::Cache)>,
) -> LayoutJob {
    let mut j = LayoutJob::default();
    j.wrap.max_width = w;
    let mut code = false;
    let mut strong = false;
    let mut italic = false;
    let mut under = false;
    let mut strike = false;
    let mut mark = None;
    let tables = if o.hide && cell.is_none() {
        grid::rows(s)
    } else {
        Default::default()
    };
    let mut at = 0;
    for (i, l) in s.split_inclusive('\n').enumerate() {
        let fence = cell.is_none() && l.trim_start().starts_with("```");
        let hashes = l.bytes().take_while(|b| *b == b'#').count();
        let h =
            cell.is_none() && (1..=6).contains(&hashes) && l.as_bytes().get(hashes) == Some(&b' ');
        at += l.len();
        let table = tables.get(&(at - l.len()));
        let photo = if o.hide && !code {
            doc.and_then(|(_, cache)| cache.picture(l, w))
        } else {
            None
        };
        if photo.is_some() || table.is_some() {
            let row_height = if let Some((_, size)) = photo {
                size.y + 14.
            } else if let (Some((cells, weights, idx)), Some((fonts, _))) = (table, doc) {
                grid::height(fonts, cells, weights, w, p, o, *idx == 0)
            } else {
                o.size + 19.
            };
            j.append(
                l,
                0.,
                TextFormat {
                    font_id: FontId::proportional(0.1),
                    line_height: Some(row_height),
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
        let item = cell.is_none().then(|| lists::item(l)).flatten();
        let big = cell.is_none()
            && item.is_none()
            && ((i == 0 && !l.starts_with("- [") && !l.starts_with("> ") && !l.starts_with("- "))
                || l.starts_with("# "));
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
                add(l, 0., FontId::monospace(1.), clear, 25., clear, false)
            } else {
                add(
                    l,
                    0.,
                    FontId::monospace(o.code),
                    if fence { p.dim } else { p.fg },
                    height.max(o.code + 3.),
                    clear,
                    false,
                )
            }
            continue;
        }
        if cell.is_none() && o.hide && l.trim() == "---" {
            add(l, 0., FontId::proportional(1.), clear, height, clear, false);
            continue;
        }
        let quote = cell.is_none() && (l.starts_with("> ") || l.trim_end() == ">");
        let mut text = l;
        if let Some(item) = item.filter(|_| o.hide) {
            add(
                &l[..item.width],
                item.offset + if item.check.is_some() { 22. } else { 18. },
                FontId::proportional(0.1),
                clear,
                height,
                clear,
                false,
            );
            text = &l[item.width..];
        } else if o.hide && (h || quote) {
            let start = l.find(' ').map_or(1, |i| i + 1);
            add(
                &l[..start],
                0.,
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
            if let Some(ch @ ('\u{fe0f}' | '\u{fe0e}' | '\u{200d}')) = text.chars().next() {
                j.append(
                    &text[..ch.len_utf8()],
                    0.,
                    TextFormat {
                        font_id: FontId::proportional(0.1),
                        color: clear,
                        line_height: Some(lh),
                        ..Default::default()
                    },
                );
                text = &text[ch.len_utf8()..];
                continue;
            }
            if !mono && (text.starts_with('[') || text.starts_with("![")) {
                if let Some((0, b, caption, _)) = link_at(text, Some(0)) {
                    let begin = if text.starts_with('!') { 2 } else { 1 };
                    let hidden = TextFormat {
                        font_id: FontId::proportional(if o.hide { 0.1 } else { sz }),
                        color: if o.hide { clear } else { p.dim },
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
            if !mono && text.starts_with(['h', 'H']) {
                if let Some(url) = links::bare(text) {
                    j.append(
                        url,
                        0.,
                        TextFormat {
                            font_id: FontId::proportional(sz),
                            color: p.ac,
                            underline: Stroke::new(1., p.ac),
                            line_height: Some(lh),
                            ..Default::default()
                        },
                    );
                    text = &text[url.len()..];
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
                        if t == "`" && o.hide { 3. } else { 0. },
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
                .find(|(idx, ch)| {
                    (!mono
                        && matches!(ch, 'h' | 'H')
                        && text[..*idx].ends_with(|c: char| c.is_whitespace() || "(<".contains(c)))
                        || matches!(
                            ch,
                            '*' | '='
                                | '`'
                                | '~'
                                | '_'
                                | '['
                                | '!'
                                | '\u{fe0f}'
                                | '\u{fe0e}'
                                | '\u{200d}'
                        )
                })
                .map_or(text.len(), |(i, _)| i);
            let chunk = &text[..len];
            for word in chunk.split_inclusive(char::is_whitespace) {
                let tag =
                    cell.is_none() && word.starts_with('#') && word.trim().len() > 1 && !h && !mono;
                let font = if mono {
                    FontId::monospace(o.code)
                } else if strong || h || big || cell == Some(true) {
                    bold(sz)
                } else {
                    FontId::proportional(sz)
                };
                let bg = if let Some(index) = mark {
                    mix(p.bg, rgb(HUES[index]), 42)
                } else {
                    clear
                };
                let col = if tag && o.hide {
                    Color32::WHITE
                } else if tag {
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
pub fn code_badges(
    galley: &Galley,
    row: &egui::epaint::text::Row,
    origin: Vec2,
    p: Palette,
    bg: &mut Vec<Shape>,
) {
    let mono = |g: &egui::epaint::text::Glyph| {
        galley.job.sections[g.section_index as usize]
            .format
            .font_id
            .family
            == FontFamily::Monospace
    };
    let mut i = 0;
    while i < row.glyphs.len() {
        if !mono(&row.glyphs[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < row.glyphs.len() && mono(&row.glyphs[i]) {
            i += 1
        }
        let a = &row.glyphs[start];
        let b = &row.glyphs[i - 1];
        let top = (a.pos.y - a.font_ascent - 1.).max(row.rect.top() + 1.);
        let bottom = (top + a.font_height + 2.).min(row.rect.bottom() - 1.);
        bg.push(Shape::rect_filled(
            Rect::from_min_max(pos2(a.pos.x - 3., top), pos2(b.max_x() + 3., bottom))
                .translate(origin),
            4,
            mix(p.bg, p.fg, 14),
        ));
    }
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
    if o.hide {
        fences::snap(u.ctx(), id, &n.text, false);
    }
    let focused = !tools.busy() && u.memory(|m| m.has_focus(id));
    let indented = focused && lists::tab(u.ctx(), id, &mut n.text);
    if !tools.busy()
        && o.hide
        && u.memory(|m| m.has_focus(id))
        && u.input(|i| {
            (i.key_pressed(egui::Key::Enter) || i.key_pressed(egui::Key::Backspace))
                && !i.modifiers.shift
        })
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
                if u.input(|i| i.key_pressed(eg::Key::Backspace)) {
                    // Delete the whole hidden prefix instead of exposing half a checkbox.
                    if let Some(item) = lists::item(line).filter(|i| i.width == line.len()) {
                        let ws = lists::indent(line);
                        let skip = if ws.is_empty() {
                            0
                        } else {
                            lists::shallower(ws).len()
                        };
                        let start = sel.start - item.width;
                        let end = if ws.is_empty() {
                            sel.start
                        } else {
                            start + ws.len() - skip
                        };
                        cursor(u.ctx(), id, start..end);
                    }
                } else {
                    lists::enter(
                        u.ctx(),
                        id,
                        line,
                        sel.start,
                        after.is_empty() || after.starts_with('\n'),
                    );
                    for suffix in ["**", "~~", "__", "==", "*", "`"] {
                        if after.starts_with(suffix) && line.contains(suffix) {
                            let at = sel.start + suffix.len();
                            cursor(u.ctx(), id, at..at);
                            break;
                        }
                    }
                }
            }
        }
    }
    tools.media.prepare(u.ctx(), id, n);
    let mut lay = |u: &Ui, t: &str, w: f32| {
        u.fonts(|f| f.layout_job(layout(t, p, w, o, None, Some((f, &tools.media)))))
    };
    let previous = TextEdit::load_state(u.ctx(), id).and_then(|st| st.cursor.char_range());
    let mut guard = fences::Guard {
        text: &mut n.text,
        blocked: false,
    };
    let buffer: &mut dyn TextBuffer = if o.hide { &mut guard } else { guard.text };
    let out = TextEdit::multiline(buffer)
        // Never let a focus transition turn Tab into a replacement of the selection.
        .lock_focus(focused)
        .id(id)
        .frame(false)
        .desired_width(f32::INFINITY)
        // Keep padding outside text layout so soft wraps share the same gutter.
        .margin(Margin::symmetric(16, 2))
        .desired_rows(18)
        .font(FontId::proportional(o.size))
        .hint_text("Заголовок")
        .layouter(&mut lay)
        .show(u);
    if o.hide {
        if guard.blocked {
            let mut state = out.state.clone();
            state.cursor.set_char_range(previous);
            state.store(u.ctx(), id);
            u.ctx().request_repaint();
        }
        fences::snap(u.ctx(), id, &n.text, true);
    }
    if typing {
        if n.text.starts_with("\n\n#") {
            let mut st = out.state.clone();
            st.cursor
                .set_char_range(Some(CCursorRange::one(CCursor::new(0))));
            st.store(u.ctx(), id);
        }
        out.response.request_focus()
    }
    links::interact(u, &out, p, o.hide);
    let tables = if o.hide {
        grid::rows(&n.text)
    } else {
        Default::default()
    };
    let mut bg = vec![];
    let mut table_id = 0;
    let mut replacement = None;
    let mut quote = false;
    if !o.hide || u.memory(|m| m.has_focus(id)) {
        tools.range_selection = None;
        tools.cell = None
    }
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
    let right = out.response.rect.right() - 16.;
    let block = |a, b| {
        Shape::rect_filled(
            Rect::from_min_max(pos2(left - 14., a + 2.), pos2(right + 14., b - 2.)),
            5,
            mix(p.bg, p.fg, 6),
        )
    };
    for row in &out.galley.rows {
        let line: String = row.glyphs.iter().map(|g| g.chr).collect();
        let r = row.rect.translate(offset);
        if first {
            quote = line.starts_with("> ") || line.trim_end() == ">";
        }
        if let Some((_, _, idx)) = tables.get(&off) {
            if *idx == 0 {
                if let Some(change) = grid::inline(
                    u,
                    &n.text,
                    off,
                    id,
                    table_id,
                    pos2(left, r.top()),
                    right - left,
                    p,
                    o,
                    tools,
                ) {
                    replacement = Some(change)
                }
                table_id += 1;
            }
            off += line.len() + usize::from(row.ends_with_newline);
            first = row.ends_with_newline;
            continue;
        }
        tools.find.paint(u, row, offset, off, p.ac);
        if o.hide && !code {
            if let Some((texture, size)) = tools.media.picture(&line, right - left) {
                let rect = Rect::from_center_size(pos2((left + right) * 0.5, r.center().y), size);
                painter.image(
                    texture,
                    rect,
                    Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
                    Color32::WHITE,
                );
                u.interact(rect, id.with(("photo", off)), Sense::click())
                    .context_menu(|u| {
                        if u.button("Удалить изображение").clicked() {
                            replacement = Some((
                                off..off + line.len() + usize::from(row.ends_with_newline),
                                String::new(),
                            ));
                            u.close_menu()
                        }
                    });
            }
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
            code_badges(&out.galley, row, offset, p, &mut bg);
            if let Some(item) = lists::item(&line).filter(|_| first) {
                let center = pos2(left + item.offset + 9., r.center().y);
                if let Some((index, checked)) = item.check {
                    let rect = Rect::from_center_size(center, Vec2::splat(20.));
                    let hit = u
                        .interact(rect, id.with(("task", off)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if hit.hovered() {
                        painter.rect_filled(rect, 6, p.ac.gamma_multiply(0.15));
                    }
                    let box_rect = Rect::from_center_size(center, Vec2::splat(15.));
                    if checked {
                        painter.rect_filled(box_rect, 4, p.ac);
                        painter.text(
                            center,
                            Align2::CENTER_CENTER,
                            ic::CHECK,
                            FontId::proportional(14.),
                            p.bg,
                        );
                    } else {
                        painter.rect_stroke(
                            box_rect,
                            4,
                            Stroke::new(1.5, p.ac),
                            StrokeKind::Inside,
                        );
                    }
                    if hit.clicked() {
                        toggle = Some((off + index, checked));
                    }
                } else {
                    painter.circle_filled(center, 2.6, p.ac);
                }
            }
            if line.trim() == "---" {
                bg.push(Shape::line_segment(
                    [pos2(left, r.center().y), pos2(right, r.center().y)],
                    Stroke::new(1., p.line),
                ))
            }
            if quote {
                bg.push(Shape::rect_filled(
                    Rect::from_min_size(pos2(left - 12., r.top() - 0.5), vec2(4., r.height() + 1.)),
                    0,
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
        let r = Rect::from_min_size(pos2(right - 17., y + 4.), vec2(28., 19.));
        if painter.clip_rect().intersects(r) {
            let button = id.with(("copy", i));
            let status = tools.feedback.status(button);
            let res = u
                .interact(r, button, Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(match status {
                    Some(true) => "Скопировано",
                    Some(false) => "Повторить копирование",
                    None => "Скопировать код",
                });
            if res.hovered() || status.is_some() {
                painter.rect_filled(
                    r,
                    5,
                    mix(
                        p.bg,
                        p.ac,
                        if res.is_pointer_button_down_on() {
                            35
                        } else {
                            18
                        },
                    ),
                );
            }
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                match status {
                    Some(true) => ic::CHECK,
                    Some(false) => ic::WARNING,
                    None => ic::COPY,
                },
                FontId::proportional(16.),
                if res.hovered() || status.is_some() {
                    p.ac
                } else {
                    p.dim
                },
            );
            if res.clicked() {
                tools.feedback.from_block(button);
                u.ctx()
                    .copy_text(src.strip_suffix('\n').unwrap_or(&src).to_string())
            }
        }
    }
    if let Some((span, value)) = replacement {
        n.text.replace_range(span, &value);
        u.ctx().request_repaint();
        return true;
    }
    if let Some((pos, checked)) = toggle {
        if matches!(n.text.get(pos..pos + 1), Some("x" | "X" | " ")) {
            n.text
                .replace_range(pos..pos + 1, if checked { " " } else { "x" });
            return true;
        }
    }
    indented || out.response.changed()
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
    c.memory_mut(|m| {
        // Re-requesting the current focus resets the widget's Tab filter.
        if !m.has_focus(id) {
            m.request_focus(id);
        }
    });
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
            let ws = lists::indent(line);
            let line = &line[ws.len()..];
            output.push_str(ws);
            let mut clean = line;
            if let Some(item) = lists::item(line) {
                clean = &line[item.width..];
            } else if let Some((part, rest)) = line.split_once(' ') {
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
            let same = if action == 2 {
                lists::item(line).is_some_and(|i| i.check.is_none())
            } else if action == 1 {
                lists::item(line).is_some_and(|i| i.check.is_some())
            } else {
                line.starts_with(&prefix)
            };
            if !same {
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

use super::*;
use markdown::Span;
#[derive(Default)]
pub struct GridEdit {
    pub cells: Vec<Vec<String>>,
    pub align: Vec<usize>,
    pub row: usize,
    pub col: usize,
}
fn cells(l: &str) -> Option<Vec<String>> {
    let body = l.trim().strip_prefix('|')?.strip_suffix('|')?;
    if body.contains("\\|") {
        return None;
    }
    Some(
        body.split('|')
            .map(|x| {
                let x = x.strip_prefix(' ').unwrap_or(x);
                x.strip_suffix(' ').unwrap_or(x).to_owned()
            })
            .collect(),
    )
}
impl GridEdit {
    pub fn blank() -> Self {
        Self {
            cells: vec![
                vec!["Заголовок".into(), "Значение".into()],
                vec![String::new(); 2],
            ],
            align: vec![0; 2],
            ..Default::default()
        }
    }
    pub fn detect(s: &str, at: usize) -> Option<(Self, Span)> {
        let mut pos = 0;
        let mut block = String::new();
        let mut start = 0;
        let mut code = false;
        for line in s.split_inclusive('\n').chain(std::iter::once("")) {
            if line.trim_start().starts_with("```") {
                code = !code
            }
            if !code && line.trim().starts_with('|') && line.trim().ends_with('|') {
                if block.is_empty() {
                    start = pos
                }
                block.push_str(line)
            } else if !block.is_empty() {
                let end = start + block.trim_end_matches('\n').len();
                if (start..=end).contains(&at) {
                    let mut rows: Vec<_> = block.lines().map(cells).collect::<Option<_>>()?;
                    if rows.len() < 2
                        || rows[0].is_empty()
                        || rows.iter().any(|r| r.len() != rows[0].len())
                    {
                        return None;
                    }
                    let sep = rows.remove(1);
                    if !sep.iter().all(|x| {
                        let v = x.trim().trim_matches(':');
                        !v.is_empty() && v.chars().all(|c| c == '-')
                    }) {
                        return None;
                    }
                    let align = sep
                        .iter()
                        .map(|x| {
                            if x.trim().ends_with(':') {
                                if x.trim().starts_with(':') {
                                    1
                                } else {
                                    2
                                }
                            } else {
                                0
                            }
                        })
                        .collect();
                    return Some((
                        Self {
                            cells: rows,
                            align,
                            ..Default::default()
                        },
                        start..end,
                    ));
                }
                block.clear()
            }
            pos += line.len();
        }
        None
    }
    fn weights(&self) -> Vec<f32> {
        let mut weights: Vec<_> = (0..self.align.len())
            .map(|i| {
                self.cells
                    .iter()
                    .map(|row| row[i].chars().count())
                    .max()
                    .unwrap_or(0)
                    .clamp(5, 48) as f32
            })
            .collect();
        let sum = weights.iter().sum::<f32>();
        let min = 0.45 / weights.len() as f32;
        for w in &mut weights {
            *w = min + 0.55 * *w / sum
        }
        weights
    }
    pub fn markdown(&self) -> String {
        let mut out = vec![];
        for (i, row) in self.cells.iter().enumerate() {
            out.push(format!("| {} |", row.join(" | ")));
            if i == 0 {
                out.push(format!(
                    "| {} |",
                    self.align
                        .iter()
                        .map(|&a| ["---", ":---:", "---:"][a])
                        .collect::<Vec<_>>()
                        .join(" | ")
                ))
            }
        }
        out.join("\n")
    }
    pub fn op(&mut self, act: usize) {
        let rows = self.cells.len();
        let cols = self.align.len();
        let r = self.row;
        let c = self.col;
        match act {
            0 | 1 => {
                self.row += act;
                self.cells.insert(self.row, vec![String::new(); cols])
            }
            2 | 3 => {
                self.col += act - 2;
                for row in &mut self.cells {
                    row.insert(self.col, String::new())
                }
                self.align.insert(self.col, 0)
            }
            4 | 5 => {
                let dest = if act == 4 {
                    r.saturating_sub(1)
                } else {
                    (r + 1).min(rows - 1)
                };
                self.cells.swap(r, dest);
                self.row = dest
            }
            6 | 7 => {
                let dest = if act == 6 {
                    c.saturating_sub(1)
                } else {
                    (c + 1).min(cols - 1)
                };
                for row in &mut self.cells {
                    row.swap(c, dest)
                }
                self.align.swap(c, dest);
                self.col = dest
            }
            8 if rows > 1 => {
                self.cells.remove(r);
                self.row = r.min(rows - 2)
            }
            9 if cols > 1 => {
                for row in &mut self.cells {
                    row.remove(c);
                }
                self.align.remove(c);
                self.col = c.min(cols - 2)
            }
            _ => {}
        }
    }
    fn menu(&mut self, u: &mut Ui, changed: &mut bool) {
        u.menu_button("Скопировать как", |u| {
            if u.button("Markdown").clicked() {
                u.ctx().copy_text(self.markdown());
                u.close_menu()
            }
            if u.button("TSV для Excel").clicked() {
                u.ctx().copy_text(
                    self.cells
                        .iter()
                        .map(|r| r.join("\t"))
                        .collect::<Vec<_>>()
                        .join("\n"),
                );
                u.close_menu()
            }
        });
        u.menu_button("Выровнять столбец", |u| {
            for (i, t) in ["Слева", "По центру", "Справа"].iter().enumerate() {
                if u.selectable_value(&mut self.align[self.col], i, *t)
                    .clicked()
                {
                    *changed = true;
                    u.close_menu()
                }
            }
        });
        for (i, t) in [
            "Добавить строку выше",
            "Добавить строку ниже",
            "Добавить столбец слева",
            "Добавить столбец справа",
            "Строку вверх",
            "Строку вниз",
            "Столбец влево",
            "Столбец вправо",
            "Удалить строку",
            "Удалить столбец",
        ]
        .iter()
        .enumerate()
        {
            if i % 4 == 0 {
                u.separator();
            }
            let enabled = match i {
                4 => self.row > 0,
                5 => self.row + 1 < self.cells.len(),
                6 => self.col > 0,
                7 => self.col + 1 < self.align.len(),
                8 => self.cells.len() > 1,
                9 => self.align.len() > 1,
                _ => true,
            };
            if u.add_enabled(enabled, Button::new(*t)).clicked() {
                self.op(i);
                *changed = true;
                u.close_menu()
            }
        }
    }
}
pub fn rows(text: &str) -> std::collections::BTreeMap<usize, (Vec<String>, Vec<f32>, usize)> {
    let mut map = std::collections::BTreeMap::new();
    if !text.contains('|') {
        return map;
    }
    let mut pos = 0;
    let mut in_code = false;
    let mut was = false;
    for line in text.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            in_code = !in_code
        }
        let pipe = !in_code && line.trim().starts_with('|') && line.trim().ends_with('|');
        if pipe && !was {
            if let Some((mut g, span)) = GridEdit::detect(text, pos) {
                let weights = g.weights();
                g.cells.insert(1, vec![]);
                let mut index = pos;
                for (i, (l, row)) in text[span].split_inclusive('\n').zip(g.cells).enumerate() {
                    map.insert(index, (row, weights.clone(), i));
                    index += l.len();
                }
            }
        }
        was = pipe;
        pos += line.len();
    }
    map
}

pub fn clean(text: &str) -> String {
    text.replace(['\r', '\n', '\t'], " ").replace('|', "｜")
}
pub fn count(text: &str) -> usize {
    rows(text).values().filter(|x| x.2 == 0).count()
}
pub fn cell_id(id: Id, table: usize, r: usize, c: usize) -> Id {
    id.with(("cell", table, r, c))
}
pub fn height(
    f: &egui::text::Fonts,
    row: &[String],
    weights: &[f32],
    w: f32,
    p: Palette,
    o: Options,
    header: bool,
) -> f32 {
    if row.is_empty() {
        return 1.;
    }
    row.iter()
        .zip(weights)
        .map(|(text, weight)| {
            let inner = (w * weight - 17.).max(4.);
            f.layout_job(markdown::cell(text, p, inner, o, header))
                .size()
                .y
        })
        .fold(o.size * o.spacing, f32::max)
        .ceil()
        + 12.
}

pub fn inline(
    u: &mut Ui,
    doc: &str,
    off: usize,
    id: Id,
    table: usize,
    top: Pos2,
    width: f32,
    p: Palette,
    o: Options,
    tools: &mut tools::Tools,
) -> Option<(Span, String)> {
    let (mut grid, span) = GridEdit::detect(doc, off)?;
    let cols = grid.align.len();
    let weights = grid.weights();
    let mut y = top.y;
    let mut pos = span.start;
    let table_key = id.with(("range", table));
    if let Some((key, a, b)) = tools.range_selection {
        if key == table_key && a != b {
            let copy = u.input_mut(|i| {
                let len = i.events.len();
                i.events.retain(|e| !matches!(e, Event::Copy));
                len != i.events.len()
            });
            if copy {
                let tsv = grid
                    .cells
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| (a.0.min(b.0)..=a.0.max(b.0)).contains(i))
                    .map(|(_, row)| {
                        row.iter()
                            .skip(a.1.min(b.1))
                            .take(a.1.abs_diff(b.1) + 1)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("\t")
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                u.ctx().copy_text(tsv);
            }
        }
    }
    let mut changed = false;
    let mut lines = doc[span.clone()].split_inclusive('\n');
    let mut edit = None;
    let mut next = None;
    let mut remove = false;
    for r in 0..grid.cells.len() {
        if r == 1 {
            pos += lines.next()?.len();
            y += 1.
        }
        let line = lines.next()?;
        let h = u.fonts(|f| height(f, &grid.cells[r], &weights, width, p, o, r == 0));
        let mut start = line.find('|')? + 1;
        let mut x = top.x;
        for col in 0..cols {
            let w = weights[col] * width;
            let end = start + line[start..].find('|')?;
            let base = pos + start + usize::from(line[start..end].starts_with(' '));
            start = end + 1;
            let rect = Rect::from_min_size(pos2(x, y), vec2(w, h));
            x += w;
            let cid = cell_id(id, table, r, col);
            let active = u.memory(|m| m.has_focus(cid));
            let hover = u.rect_contains_pointer(rect);
            let selected = tools.range_selection.is_some_and(|(key, a, b)| {
                key == table_key
                    && a != b
                    && (a.0.min(b.0)..=a.0.max(b.0)).contains(&r)
                    && (a.1.min(b.1)..=a.1.max(b.1)).contains(&col)
            });
            u.painter().rect(
                rect,
                0,
                if active || hover || selected {
                    p.sel
                } else {
                    mix(p.bg, p.fg, if r == 0 { 9 } else { 3 })
                },
                Stroke::new(1., if active { p.ac } else { p.line }),
                StrokeKind::Inside,
            );
            if active {
                let shift = u.input(|i| i.modifiers.shift);
                let tab = u.input_mut(|i| {
                    i.consume_key(
                        if shift {
                            Modifiers::SHIFT
                        } else {
                            Modifiers::NONE
                        },
                        eg::Key::Tab,
                    )
                });
                let enter = u.input_mut(|i| i.consume_key(Modifiers::NONE, eg::Key::Enter));
                if tab || enter {
                    let index = r * cols + col;
                    let dest = if enter {
                        index + cols
                    } else if shift {
                        index.saturating_sub(1)
                    } else {
                        index + 1
                    };
                    next = Some((dest / cols, dest % cols));
                }
                if u.input_mut(|i| i.consume_key(Modifiers::NONE, eg::Key::Escape)) {
                    let at = doc[..span.end].chars().count() + usize::from(span.end < doc.len());
                    markdown::cursor(u.ctx(), id, at..at)
                }
            }
            let mut text = grid.cells[r][col].clone();
            let mut lay = |ui: &Ui, t: &str, width: f32| {
                ui.fonts(|f| f.layout_job(markdown::cell(t, p, width.max(4.), o, r == 0)))
            };
            let mut child = u.new_child(
                UiBuilder::new()
                    .id_salt(cid)
                    .max_rect(rect)
                    .layout(Layout::top_down(Align::Min)),
            );
            child.set_clip_rect(rect.intersect(u.clip_rect()));
            let back = child.painter().add(Shape::Noop);
            let mut badges = vec![];
            let output = TextEdit::multiline(&mut text)
                .id(cid)
                .frame(false)
                .desired_rows(1)
                .desired_width(f32::INFINITY)
                .min_size(rect.size())
                .margin(Margin::symmetric(8, 6))
                .horizontal_align([Align::Min, Align::Center, Align::Max][grid.align[col]])
                .return_key(None)
                .layouter(&mut lay)
                .show(&mut child);
            links::interact(&child, &output, p, o.hide);
            let res = output.response;
            if res.clicked() || res.drag_started() {
                let anchor = tools
                    .range_selection
                    .filter(|(key, _, _)| *key == table_key && u.input(|i| i.modifiers.shift))
                    .map_or((r, col), |(_, a, _)| a);
                tools.range_selection = Some((table_key, anchor, (r, col)));
                u.ctx().request_repaint();
            }
            if hover && u.input(|i| i.pointer.primary_down() && i.pointer.is_decidedly_dragging()) {
                if let Some((key, _, end)) = &mut tools.range_selection {
                    if *key == table_key {
                        *end = (r, col)
                    }
                }
            }
            if res.has_focus() {
                tools.cell = Some((cid, off, r, col));
            }
            if res.changed() {
                edit = Some((r, col, clean(&text)))
            }
            let mut byte = base;
            for row in &output.galley.rows {
                markdown::code_badges(
                    &output.galley,
                    row,
                    output.galley_pos.to_vec2(),
                    p,
                    &mut badges,
                );
                tools
                    .find
                    .paint(&child, row, output.galley_pos.to_vec2(), byte, p.ac);
                byte += row.glyphs.iter().map(|g| g.chr.len_utf8()).sum::<usize>();
            }
            child.painter().set(back, Shape::Vec(badges));
            res.context_menu(|u| {
                grid.row = r;
                grid.col = col;
                grid.menu(u, &mut changed);
                u.separator();
                if u.button("Удалить таблицу").clicked() {
                    remove = true;
                    u.close_menu()
                }
            });
            if changed || remove {
                break;
            }
        }
        if changed || remove {
            break;
        }
        y += h;
        pos += line.len();
    }
    if remove {
        return Some((span, String::new()));
    }
    if let Some((r, col, text)) = edit {
        if let Some(cell) = grid.cells.get_mut(r).and_then(|row| row.get_mut(col)) {
            *cell = text;
            changed = true
        }
    }
    if let Some((r, col)) = next {
        if r >= grid.cells.len() {
            grid.cells.push(vec![String::new(); cols]);
            changed = true
        }
        markdown::cursor(
            u.ctx(),
            cell_id(id, table, r, col),
            0..grid.cells[r][col].chars().count(),
        );
    }
    changed.then(|| (span, grid.markdown()))
}

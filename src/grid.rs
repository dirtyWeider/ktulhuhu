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
    Some(body.split('|').map(|x| x.trim().to_owned()).collect())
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
                        let v = x.trim_matches(':');
                        !v.is_empty() && v.chars().all(|c| c == '-')
                    }) {
                        return None;
                    }
                    let align = sep
                        .iter()
                        .map(|x| {
                            if x.ends_with(':') {
                                if x.starts_with(':') {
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
    pub fn ui(&mut self, u: &mut Ui, p: Palette) {
        u.set_width(550.);
        u.horizontal(|u| {
            u.label(RichText::new("Таблица").font(bold(17.)));
            u.with_layout(Layout::right_to_left(Align::Center), |u| {
                u.menu_button(
                    RichText::new(ic::DOTS_THREE_VERTICAL).size(20.).color(p.ac),
                    |u| {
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
                            for (i, t) in ["Слева", "По центру", "Справа"].iter().enumerate()
                            {
                                if u.selectable_value(&mut self.align[self.col], i, *t)
                                    .clicked()
                                {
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
                                u.close_menu()
                            }
                        }
                    },
                );
                if u.button("+ Столбец").clicked() {
                    self.op(3)
                }
                if u.button("+ Строка").clicked() {
                    self.op(1)
                }
            });
        });
        u.add_space(12.);
        ScrollArea::both().max_height(310.).show(u, |u| {
            u.spacing_mut().item_spacing = Vec2::splat(1.);
            for (i, row) in self.cells.iter_mut().enumerate() {
                u.horizontal(|u| {
                    for (j, v) in row.iter_mut().enumerate() {
                        let active = (i, j) == (self.row, self.col);
                        let res = u.add(
                            TextEdit::singleline(v)
                                .desired_width(157.)
                                .margin(Margin::same(9))
                                .font(if i == 0 {
                                    bold(14.)
                                } else {
                                    FontId::proportional(14.)
                                })
                                .horizontal_align(
                                    [Align::Min, Align::Center, Align::Max][self.align[j]],
                                )
                                .background_color(if active {
                                    p.sel
                                } else if i == 0 {
                                    mix(p.bg, p.fg, 10)
                                } else {
                                    p.side
                                }),
                        );
                        if res.has_focus() || res.clicked() {
                            self.row = i;
                            self.col = j
                        }
                    }
                });
            }
        });
    }
}
pub fn rows(text: &str) -> std::collections::BTreeMap<usize, (Vec<String>, Vec<usize>, usize)> {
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
                g.cells.insert(1, vec![]);
                let mut index = pos;
                for (i, (l, row)) in text[span].split_inclusive('\n').zip(g.cells).enumerate() {
                    map.insert(index, (row, g.align.clone(), i));
                    index += l.len();
                }
            }
        }
        was = pipe;
        pos += line.len();
    }
    map
}

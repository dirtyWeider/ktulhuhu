use super::*;
use std::collections::BTreeMap;
pub const ICONS: &[(&str, &str)] = &[
    ("Авто", ic::HASH),
    ("Windows виндовс", ic::WINDOWS_LOGO),
    ("Linux линукс", ic::LINUX_LOGO),
    ("Apple мак", ic::APPLE_LOGO),
    ("Android андроид", ic::ANDROID_LOGO),
    ("GitHub", ic::GITHUB_LOGO),
    ("Код code", ic::CODE),
    ("Терминал shell", ic::TERMINAL),
    ("Процессор cpu", ic::CPU),
    ("Монитор", ic::MONITOR),
    ("Ноутбук", ic::LAPTOP),
    ("Телефон", ic::DEVICE_MOBILE),
    ("Сервер", ic::HARD_DRIVES),
    ("База данных SQL", ic::DATABASE),
    ("Сеть", ic::NETWORK),
    ("Интернет", ic::GLOBE),
    ("Облако", ic::CLOUD),
    ("Связь wifi", ic::WIFI_HIGH),
    ("Пароли ключ", ic::KEY),
    ("Замок", ic::LOCK),
    ("Щит защита", ic::SHIELD),
    ("Инструменты", ic::WRENCH),
    ("Энергия", ic::LIGHTNING),
    ("Настройки", ic::GEAR),
    ("Работа", ic::BRIEFCASE),
    ("Дом", ic::HOUSE),
    ("Автомобиль", ic::CAR),
    ("Путешествия", ic::AIRPLANE),
    ("Место", ic::MAP_PIN),
    ("Календарь", ic::CALENDAR),
    ("Книга", ic::BOOK_OPEN),
    ("Заметка", ic::NOTE),
    ("Папка", ic::FOLDER_OPEN),
    ("Слои", ic::STACK),
    ("Чат", ic::CHAT),
    ("Почта", ic::ENVELOPE),
    ("Избранное", ic::STAR),
    ("Личное", ic::HEART),
    ("Важное", ic::WARNING_CIRCLE),
    ("Идея", ic::LIGHTBULB),
    ("Задача", ic::CHECK_SQUARE),
    ("Часы", ic::CLOCK),
    ("Фотографии", ic::CAMERA),
    ("Музыка", ic::MUSIC_NOTE),
    ("Игры", ic::GAME_CONTROLLER),
    ("Кофе", ic::COFFEE),
    ("Природа", ic::TREE),
    ("Луна", ic::MOON),
];
#[derive(Default, Clone)]
pub struct Tags {
    pub entries: BTreeMap<String, (usize, bool)>,
    pub workspace: String,
    pub target: String,
    pub name: String,
    pub selected: usize,
    pub query: String,
    pub delete: bool,
    pub error: String,
}
impl Tags {
    pub fn parse(data: &str) -> Self {
        let mut me = Self::default();
        for l in data.lines() {
            let mut f = l.split('\t');
            if let (Some(name), Some(i), Some(pin)) = (f.next(), f.next(), f.next()) {
                me.entries.insert(
                    name.into(),
                    (
                        i.parse::<usize>().unwrap_or(0).min(ICONS.len() - 1),
                        pin == "1",
                    ),
                );
            }
        }
        me
    }
    fn encode(&self) -> String {
        self.entries
            .iter()
            .map(|(s, (i, p))| format!("{s}\t{i}\t{}\n", *p as u8))
            .collect()
    }
    pub fn info(&self, t: &str) -> (usize, bool) {
        self.entries.get(t).copied().unwrap_or_default()
    }
    pub fn start(&mut self, t: &str, delete: bool) {
        self.name = t.into();
        self.target = t.into();
        self.selected = self.info(t).0;
        self.delete = delete;
        self.query.clear();
        self.error.clear()
    }
}
pub fn inside(t: &str, base: &str) -> bool {
    base.is_empty() || t == base || t.strip_prefix(base).is_some_and(|s| s.starts_with('/'))
}
fn remap(t: &str, old: &str, new: &str) -> String {
    if !inside(t, old) {
        return t.to_string();
    }
    if new.is_empty() {
        return String::new();
    }
    format!("{new}{}", &t[old.len()..])
}
// All offsets refer to the original UTF-8 bytes, including text preceding Cyrillic tags.
pub fn spans(s: &str) -> Vec<(std::ops::Range<usize>, String)> {
    let mut ans = vec![];
    let mut pos = 0;
    let mut fenced = false;
    for line in s.split_inclusive('\n') {
        if line.trim_start().starts_with("```") {
            fenced = !fenced
        } else if !fenced {
            let mut code = false;
            let mut before = true;
            for (i, ch) in line.char_indices() {
                if ch == '`' {
                    code = !code
                }
                if !code && before && ch == '#' {
                    let raw = &line[i + 1..];
                    let end = raw
                        .find(|c: char| !c.is_alphanumeric() && !"-_/".contains(c))
                        .unwrap_or(raw.len());
                    let tag = raw[..end].trim_end_matches('/');
                    if !tag.is_empty() && !tag.contains("//") && !tag.starts_with('/') {
                        ans.push((pos + i..pos + i + 1 + tag.len(), tag.to_lowercase()))
                    }
                }
                before = ch.is_whitespace();
            }
        }
        pos += line.len();
    }
    ans
}
pub fn rewrite(s: &str, old: &str, new: &str) -> Option<String> {
    let mut out = None;
    for (range, t) in spans(s).into_iter().rev() {
        if inside(&t, old) {
            let target = remap(&t, old, new);
            let rep = if target.is_empty() {
                String::new()
            } else {
                format!("#{target}")
            };
            out.get_or_insert_with(|| s.to_owned())
                .replace_range(range, &rep)
        }
    }
    out
}
impl App {
    pub fn pin_tag(&mut self, t: &str) -> Res<()> {
        let mut tags = self.tag_ui.clone();
        let (i, p) = tags.info(t);
        tags.entries.insert(t.into(), (i, !p));
        self.db.apply_tags(
            self.zone,
            self.keys[self.zone as usize].as_ref(),
            &tags.encode(),
            &[],
        )?;
        self.tag_ui = tags;
        Ok(())
    }
    pub fn change_tag(&mut self) -> Res<()> {
        self.save()?;
        let old = &self.tag_ui.target;
        let new = if self.tag_ui.delete {
            String::new()
        } else {
            self.tag_ui
                .name
                .trim()
                .trim_start_matches('#')
                .to_lowercase()
        };
        if old.is_empty()
            || (!self.tag_ui.delete
                && (new.split('/').any(str::is_empty)
                    || !new
                        .chars()
                        .all(|c| c.is_alphanumeric() || "-_/".contains(c))))
        {
            return Err("Укажите путь без пробелов и пустых уровней".into());
        }
        if !new.is_empty()
            && old != &new
            && (inside(&new, old)
                || self.notes.iter().any(|n| {
                    tags(&n.text)
                        .iter()
                        .any(|t| inside(t, &new) && !inside(t, old))
                }))
        {
            return Err("Путь уже занят или вложен в исходный тег".into());
        }
        let mut next = Tags::default();
        for (t, v) in &self.tag_ui.entries {
            let key = remap(t, old, &new);
            if !key.is_empty() {
                next.entries.insert(key, *v);
            }
        }
        if !new.is_empty() {
            next.entries
                .insert(new.clone(), (self.tag_ui.selected, self.tag_ui.info(old).1));
        }
        next.workspace = remap(&self.tag_ui.workspace, old, &new);
        let mut changes = vec![];
        if old != &new {
            for (i, n) in self.notes.iter().enumerate() {
                if let Some(text) = rewrite(&n.text, old, &new) {
                    changes.push((
                        i,
                        Note {
                            id: n.id,
                            images: n.images.clone(),
                            secret: n.secret,
                            text,
                            pin: n.pin,
                            state: n.state,
                            stamp: now(),
                        },
                    ))
                }
            }
        }
        self.db.apply_tags(
            self.zone,
            self.keys[self.zone as usize].as_ref(),
            &next.encode(),
            &changes,
        )?;
        for (i, n) in changes {
            self.notes[i] = n
        }
        self.tag = remap(&self.tag, old, &new);
        self.closed.clear();
        self.epoch += 1;
        self.tag_ui = next;
        self.page = Page::Desk;
        Ok(())
    }
    pub fn tag_dialog(&mut self, c: &Context, p: Palette) -> Res<()> {
        let mut ok = false;
        let mut cancel = c.input(|i| i.key_pressed(eg::Key::Escape));
        let t = &mut self.tag_ui;
        CentralPanel::default().frame(Frame::new().fill(p.side)).show(c,|u|{
 u.add_space(((u.available_height()-if t.delete{240.}else{480.})/2.).max(5.));
 u.vertical_centered(|u|{Frame::new().fill(p.bg).corner_radius(17).stroke(Stroke::new(1.,p.line)).inner_margin(19).show(u,|u|{
 u.set_width(358.);
 u.label(RichText::new(if t.delete{"Удалить тег"}else{"Редактировать тег"}).font(bold(16.)));u.add_space(16.);
 if t.delete{
 let count=self.notes.iter().filter(|n|tags(&n.text).iter().any(|s|inside(s,&t.target))).count();
 label(u,&format!("Убрать #{} и все вложенные теги из заметок ({count})? Сами заметки сохранятся.",t.target),14.,p.fg);u.add_space(15.);
 }else{
 let input=u.add(TextEdit::singleline(&mut t.name).id_salt("tag-name").font(FontId::proportional(16.)).desired_width(336.).margin(Margin::same(9)));
 if input.lost_focus()&&c.input(|i|i.key_pressed(eg::Key::Enter)){ok=true}
 }
 u.add_space(9.);
 u.horizontal(|u|{
 label(u,ICONS[t.selected].1,23.,p.ac);
 u.with_layout(Layout::right_to_left(Align::Center),|u|{
 let bg=if t.delete{rgb(0xff8476)}else{rgb(0xffbd4a)};
 ok|=u.add(Button::new(RichText::new(if t.delete{"Удалить"}else{"Готово"}).font(bold(13.)).color(Color32::BLACK)).fill(bg).corner_radius(6).min_size(vec2(86.,29.))).clicked();
 cancel|=u.button("Отмена").clicked();
 });});
 if !t.delete{
 u.add_space(12.);
 let q=t.query.to_lowercase();let visible:Vec<_>=ICONS.iter().enumerate().filter(|(_,v)|v.0.to_lowercase().contains(&q)).collect();
 ScrollArea::vertical().max_height(240.).auto_shrink([false,false]).show(u,|u|{
 for row in visible.chunks(6){u.horizontal(|u|{for &(i,(name,g))in row{let on=i==t.selected;
 let b=Button::new(RichText::new(*g).size(23.).color(if on{p.ac}else{p.dim})).min_size(vec2(49.,40.)).fill(if on{p.sel}else{p.bg});
 if u.add(b).on_hover_text(*name).clicked(){t.selected=i}}});}
 });
 u.add_space(9.);u.add(TextEdit::singleline(&mut t.query).hint_text("Поиск значка").desired_width(336.).margin(Margin::same(8)));
 }
 if !t.error.is_empty(){label(u,&t.error,13.,rgb(0xf17e58))}
 });});});
        if cancel {
            self.tag_ui.start("", false);
            self.page = Page::Desk
        } else if ok {
            if let Err(e) = self.change_tag() {
                self.tag_ui.error = e;
            }
        }
        Ok(())
    }
}

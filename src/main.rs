#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod access;
mod chrome;
mod db;
mod feedback;
mod fences;
mod find;
mod grid;
mod links;
mod lists;
mod markdown;
mod media;
mod overview;
mod panes;
mod prefs;
mod tagui;
mod tools;
use prefs::Options;
mod style;
mod syntax;
use db::{new_note, now, Db, Note, Res};
use egui::{self as eg, *};
use egui_phosphor::regular as ic;
use std::time::{Duration, Instant};
use style::*;
use zeroize::Zeroize;
#[derive(Clone, Copy, PartialEq)]
enum Page {
    Desk,
    Themes,
    Password(bool, bool),
    Delete(i64),
    Reveal,
    Enroll,
    Tag,
}
struct App {
    tools: tools::Tools,
    overview: overview::Overview,
    combo: usize,
    recording: bool,
    tag_ui: tagui::Tags,
    icons: Vec<TextureHandle>,
    options: Options,
    tab: usize,
    search: bool,

    info: bool,
    compact: bool,
    closed: std::collections::BTreeSet<String>,
    scene: Option<TextureHandle>,
    unlocking: bool,
    db: Db,
    _guard: Option<std::fs::File>,

    keys: [Option<db::Key>; 2],
    configured: [bool; 2],
    zone: bool,
    notes: Vec<Note>,
    id: i64,
    filter: usize,
    tag: String,
    query: String,
    page: Page,
    theme: usize,
    logo: TextureHandle,
    pw: String,
    repeat: String,
    old: String,
    msg: String,
    focus: bool,
    typing: bool,
    dirty: bool,
    last: Instant,
    move_note: bool,
    epoch: u64,
}
fn title(n: &Note) -> &str {
    let s = n
        .text
        .lines()
        .next()
        .unwrap_or("")
        .trim_start_matches('#')
        .trim();
    if s.starts_with("```") {
        return "Фрагмент кода";
    }
    if s.is_empty() {
        "Без названия"
    } else {
        s
    }
}
fn matches(n: &Note, f: usize, t: &str, q: &str) -> bool {
    let ok = match f {
        1 => n.state == 0 && n.pin,
        2 => n.state == 0 && lists::pending(&n.text),
        3 => n.state == 1,
        4 => n.state == 2,
        _ => n.state == 0,
    };
    ok && (q.is_empty() || n.text.to_lowercase().contains(&q.to_lowercase()))
        && (t.is_empty()
            || tags(&n.text)
                .iter()
                .any(|a| a == t || a.starts_with(&format!("{t}/"))))
}
impl App {
    fn init(c: &Context, db: Db) -> Res<Self> {
        fonts(c);
        let img = image::load_from_memory(include_bytes!("../icon.png"))
            .unwrap()
            .into_rgba8();
        let logo = c.load_texture(
            "logo",
            ColorImage::from_rgba_unmultiplied([256, 256], &img),
            TextureOptions::LINEAR,
        );
        let configured = [db.locked(false)?, db.locked(true)?];
        let theme =
            db.0.query_row("SELECT theme FROM prefs WHERE id=1", [], |r| {
                r.get::<_, usize>(0)
            })
            .unwrap_or(9)
            .min(THEMES.len() - 1);
        let options = Options::get(&db);
        let logo = if options.icon == 0 {
            logo
        } else {
            prefs::logo(c, options.icon)
        };
        let mut a = Self {
            tools: Default::default(),
            overview: Default::default(),
            combo: db
                .0
                .query_row("SELECT theme FROM prefs WHERE id=11", [], |r| {
                    r.get::<_, usize>(0)
                })
                .unwrap_or(7)
                .min(77),
            recording: false,
            tag_ui: Default::default(),
            icons: vec![],
            options,
            tab: 0,
            search: false,

            info: false,
            compact: false,
            closed: Default::default(),
            scene: None,
            unlocking: false,
            db,
            _guard: None,

            keys: [None, None],
            configured,
            zone: false,
            notes: vec![],
            id: -1,
            filter: 0,
            tag: String::new(),
            query: String::new(),
            page: Page::Desk,
            theme,
            logo,
            pw: String::new(),
            repeat: String::new(),
            old: String::new(),
            msg: String::new(),
            focus: false,
            typing: false,
            dirty: false,
            last: Instant::now(),
            move_note: false,
            epoch: 0,
        };
        if configured[0] {
            a.page = Page::Password(false, false)
        } else {
            a.load(false)?
        }
        Ok(a)
    }
    fn load(&mut self, z: bool) -> Res<()> {
        let v = self.db.load(z, self.keys[z as usize].as_ref())?;
        let meta = self.db.metadata(z, self.keys[z as usize].as_ref())?;
        self.tag_ui = tagui::Tags::parse(&meta);
        self.tools = Default::default();
        self.overview = Default::default();
        self.notes = v;
        self.zone = z;
        self.info = false;
        self.compact = false;
        self.search = false;
        self.closed.clear();
        self.filter = 0;
        self.query.zeroize();
        self.tag.zeroize();
        self.id = self.notes.first().map_or(-1, |n| n.id);
        self.epoch += 1;
        self.focus = false;
        self.keys[usize::from(!z)] = None;
        self.tab = 0;
        self.typing = false;
        Ok(())
    }
    fn current(&self) -> Option<usize> {
        self.notes.iter().position(|n| n.id == self.id)
    }
    fn save(&mut self) -> Res<()> {
        if self.dirty {
            let i = self.current().ok_or("Нет заметки")?;
            self.db
                .save(&self.notes[i], self.keys[self.zone as usize].as_ref())?;
            self.dirty = false;
        }
        Ok(())
    }
    fn create(&mut self) -> Res<()> {
        self.save()?;
        let mut n = new_note(self.zone);
        let path = if self.tag.is_empty() {
            &self.tag_ui.workspace
        } else {
            &self.tag
        };
        if !path.is_empty() {
            n.text = format!("\n\n#{}", path)
        }
        self.db.save(&n, self.keys[self.zone as usize].as_ref())?;
        self.overview.deselected = false;
        self.id = n.id;
        self.notes.insert(0, n);
        self.filter = 0;
        self.query.clear();

        self.typing = true;
        Ok(())
    }
    fn clear(&mut self) {
        self.old.zeroize();
        self.pw.zeroize();
        self.repeat.zeroize();
        self.msg.clear();
        self.move_note = false
    }
    fn lock(&mut self, c: &Context) -> Res<()> {
        self.save()?;
        self.clear();
        self.keys = [None, None];
        self.zone = false;
        self.info = false;
        self.tab = 0;
        self.filter = 0;
        self.focus = false;
        self.typing = false;
        self.tag_ui = Default::default();
        self.tools = Default::default();
        self.recording = false;
        self.closed.clear();
        self.unlocking = false;
        self.overview = Default::default();
        self.notes.clear();
        self.query.zeroize();
        self.tag.zeroize();
        self.id = -1;
        self.epoch += 1;
        c.memory_mut(|m| m.data.clear());
        if self.configured[0] {
            self.page = Page::Password(false, false)
        } else {
            self.page = Page::Desk;
            self.load(false)?
        }
        Ok(())
    }
    fn begin_enrollment(&mut self) -> Res<()> {
        if self.page != Page::Password(false, false) || !self.configured[0] || self.configured[1] {
            return Err("Не удалось открыть приложение".into());
        }
        // Verify ownership without keeping the main key or loading ordinary notes.
        self.db
            .unlock(false, &self.pw)
            .map_err(|_| "Не удалось открыть приложение")?;
        self.clear();
        self.page = Page::Enroll;
        self.last = Instant::now();
        Ok(())
    }
    fn auth(&mut self, mut z: bool, set: bool) -> Res<()> {
        let enroll = self.page == Page::Enroll;
        let key = if set {
            if z && self.configured[1] && !self.zone {
                return Err("Сначала войдите в раздел".into());
            }
            if z && !self.configured[1] && self.configured[0] && !enroll {
                return Err("Требуется подтверждение входа".into());
            }
            if self.pw != self.repeat {
                return Err("Пароли не совпадают".into());
            }
            let old = if self.configured[z as usize] {
                Some(self.db.unlock(z, &self.old)?)
            } else {
                None
            };
            if self.configured[usize::from(!z)] && self.db.unlock(!z, &self.pw).is_ok() {
                return Err("Выберите другой пароль".into());
            }
            self.db.password(z, &self.pw, old.as_ref())?
        } else if !z {
            // Always try both configured records. Older installations may have
            // identical passwords; the main section wins in that case.
            let normal = self.db.unlock(false, &self.pw);
            let private = if self.configured[1] {
                self.db.unlock(true, &self.pw).ok()
            } else {
                None
            };
            match (normal, private) {
                (Ok(k), _) => k,
                (_, Some(k)) => {
                    z = true;
                    k
                }
                _ => return Err("Не удалось открыть приложение".into()),
            }
        } else {
            self.db.unlock(true, &self.pw)?
        };
        self.last = Instant::now();
        self.configured[z as usize] = true;
        self.keys[z as usize] = Some(key);
        if self.move_note {
            let result = self.transfer();
            self.keys[1] = None;
            result?;
        } else {
            let target = z && (!set || self.zone || enroll);
            if let Err(e) = self.load(target) {
                if !set || enroll {
                    self.keys[z as usize] = None;
                }
                return Err(e);
            }
        }
        self.page = Page::Desk;
        self.unlocking = false;
        self.clear();
        Ok(())
    }
    fn reveal_note(&mut self) -> Res<()> {
        if !self.zone {
            return Err("Нет доступа".into());
        }
        if self.configured[0] {
            self.keys[0] = Some(self.db.unlock(false, &self.pw)?);
        }
        let result = self.transfer();
        self.keys[0] = None;
        result
    }
    fn transfer(&mut self) -> Res<()> {
        let i = self.current().ok_or("Нет заметки")?;
        let dest = !self.zone;
        let n = &mut self.notes[i];
        n.secret = dest;
        if let Err(e) = self.db.save(n, self.keys[dest as usize].as_ref()) {
            n.secret = !dest;
            return Err(e);
        }
        self.tools = Default::default();
        self.notes.remove(i);
        self.query.zeroize();
        self.tag.zeroize();
        self.id = -1;
        if dest {
            self.keys[1] = None
        }
        self.epoch += 1;
        Ok(())
    }
    fn dialog(&mut self, c: &Context, p: Palette) -> Res<()> {
        let mut ok = false;
        let enter = c.input(|i| i.key_pressed(eg::Key::Enter));
        let mut cancel = c.input(|i| i.key_pressed(eg::Key::Escape));
        if self.page == Page::Tag {
            return self.tag_dialog(c, p);
        }
        if self.page == Page::Themes {
            return self.preferences(c, p);
        }
        if let Page::Password(z, false) = self.page {
            return self.unlock_view(c, z);
        }
        CentralPanel::default()
            .frame(Frame::new().fill(p.side))
            .show(c, |u| {
                u.add_space(((u.available_height() - 400.) * 0.5).max(5.));
                u.vertical_centered(|u| {
                    Frame::new()
                        .fill(p.bg)
                        .corner_radius(18)
                        .stroke(Stroke::new(1., p.line))
                        .inner_margin(25)
                        .show(u, |u| {
                            u.set_width(360.);
                            u.label(
                                RichText::new(if matches!(self.page, Page::Delete(_)) {
                                    ic::TRASH
                                } else {
                                    ic::LOCK_KEY
                                })
                                .size(32.)
                                .color(p.ac),
                            );
                            u.add_space(8.);
                            match self.page {
                                Page::Password(_, true) | Page::Enroll => {
                                    let private = self.page != Page::Password(false, true);
                                    let existing = self.configured[private as usize];
                                    u.label(
                                        RichText::new(if private {
                                            "Пароль личного раздела"
                                        } else {
                                            "Пароль приложения"
                                        })
                                        .font(bold(20.)),
                                    );
                                    u.add_space(8.);
                                    label(
                                        u,
                                        "Минимум 10 символов. Восстановить забытый пароль нельзя.",
                                        14.,
                                        p.dim,
                                    );
                                    u.add_space(14.);
                                    if existing {
                                        password(u, &mut self.old, "Текущий пароль")
                                    }
                                    password(u, &mut self.pw, "Новый пароль");
                                    password(u, &mut self.repeat, "Повторите пароль");
                                    u.add_space(14.);
                                    ok = primary(
                                        u,
                                        p,
                                        if existing {
                                            "Сохранить пароль"
                                        } else if private {
                                            "Создать и открыть"
                                        } else {
                                            "Установить пароль"
                                        },
                                    );
                                }
                                Page::Reveal => {
                                    u.label(
                                        RichText::new("Вернуть в обычные заметки?").font(bold(19.)),
                                    );
                                    u.add_space(10.);
                                    if self.configured[0] {
                                        password(u, &mut self.pw, "Пароль приложения")
                                    } else {
                                        label(u, "Заметка будет храниться без пароля.", 14., p.dim)
                                    }
                                    u.add_space(14.);
                                    ok = primary(u, p, "Вернуть")
                                }
                                Page::Delete(id) => {
                                    label(u, "Удалить заметку навсегда?", 19., p.fg);
                                    if let Some(n) = self.notes.iter().find(|n| n.id == id) {
                                        u.add_space(8.);
                                        label(
                                            u,
                                            &short(&markdown::plain(title(n)), 44),
                                            15.,
                                            p.dim,
                                        );
                                    }
                                    u.add_space(16.);
                                    ok = primary(u, p, "Удалить")
                                }
                                _ => unreachable!(),
                            }
                            u.add_space(6.);
                            cancel |= u.button("Отмена").clicked()
                        });
                });
            });
        if !matches!(self.page, Page::Delete(_)) {
            ok |= enter
        }
        if ok {
            match self.page {
                Page::Password(_, true) | Page::Enroll => {
                    let result = self.auth(self.page != Page::Password(false, true), true);
                    c.memory_mut(|m| m.data.clear());
                    if result.is_err() {
                        self.clear()
                    }
                    result?;
                }
                Page::Reveal => {
                    let result = self.reveal_note();
                    self.pw.zeroize();
                    c.memory_mut(|m| m.data.clear());
                    result?;
                    self.clear();
                    self.page = Page::Desk;
                }
                Page::Delete(id) => {
                    self.db
                        .0
                        .execute(
                            "DELETE FROM notes WHERE id=? AND state=2 AND secret=?",
                            rusqlite::params![id, self.zone],
                        )
                        .map_err(|e| e.to_string())?;
                    self.notes.retain(|n| n.id != id || n.state != 2);
                    if self.id == id {
                        self.id = -1;
                        self.info = false;
                    }
                    self.page = Page::Desk;
                }
                _ => {}
            }
        } else if cancel && self.page != Page::Password(false, false) {
            self.clear();
            c.memory_mut(|m| m.data.clear());
            self.page = if self.page == Page::Enroll {
                self.unlocking = false;
                Page::Password(false, false)
            } else {
                Page::Desk
            }
        }
        Ok(())
    }
    fn draw(&mut self, c: &Context) -> Res<()> {
        let p = palette(c, self.theme);
        chrome::bar(c, p, matches!(self.page, Page::Password(_, false)));
        self.save()?;
        if self.page == Page::Enroll || self.keys.iter().any(Option::is_some) {
            c.request_repaint_after(Duration::from_secs(2));
            if self.last.elapsed().as_secs() >= self.options.minutes as u64 * 60
                || c.input(|i| i.modifiers.ctrl && i.key_pressed(eg::Key::L))
            {
                self.lock(c)?;
                c.request_repaint();
                return Ok(());
            }
        }
        if c.input(|i| !i.events.is_empty()) {
            self.last = Instant::now()
        }
        if self.page != Page::Desk {
            return self.dialog(c, p);
        }
        if self.configured[1] && access::shortcut(c) == Some(self.combo) {
            return self.toggle_zone(c);
        }
        if !self.tools.busy() && c.input(|i| i.modifiers.ctrl && i.key_pressed(eg::Key::N)) {
            self.create()?
        }
        if c.input(|i| i.key_pressed(eg::Key::F11)) {
            self.focus = !self.focus
        }
        if c.input(|i| find::shortcut(i, true)) {
            self.focus = false;
            self.search = true;
        }
        if !self.focus {
            if !self.compact {
                self.nav(c, p)?;
            }
            if self.page != Page::Desk {
                return Ok(());
            }
            self.list(c, p)?;
            if self.page != Page::Desk {
                return Ok(());
            }
        }
        if !self.tools.busy() && c.input(|i| !i.raw.dropped_files.is_empty()) {
            if self.current().is_none() {
                self.create()?
            }
            if let Some(i) = self.current() {
                let id = Id::new(("document", self.id, self.epoch));
                let n = &mut self.notes[i];
                let pos = markdown::byte(&n.text, markdown::selection(c, id, &n.text).end);
                let mut at = n.text[pos..]
                    .find('\n')
                    .map_or(n.text.len(), |i| pos + i + 1);
                if let Some((_, span)) = grid::GridEdit::detect(&n.text, pos) {
                    at = (span.end + 1).min(n.text.len())
                }
                if n.text[..at]
                    .lines()
                    .filter(|l| l.trim_start().starts_with("```"))
                    .count()
                    % 2
                    == 1
                {
                    let mut end = at;
                    let mut closed = false;
                    for l in n.text[at..].split_inclusive('\n') {
                        end += l.len();
                        if l.trim_start().starts_with("```") {
                            at = end;
                            closed = true;
                            break;
                        }
                    }
                    if !closed {
                        return Err("Сначала закройте блок кода".into());
                    }
                }
                let caret = media::insert(
                    n,
                    at,
                    c.input_mut(|i| std::mem::take(&mut i.raw.dropped_files)),
                )?;
                self.dirty = true;
                n.stamp = now();
                markdown::cursor(c, id, caret..caret);
            }
        }
        self.tools.feedback.show(c, p);
        self.editor(c, p)?;
        if self.dirty {
            self.save()?;
            c.request_repaint()
        }
        Ok(())
    }
}
impl App {
    fn update(&mut self, c: &Context) {
        if let Err(e) = self.draw(c) {
            self.msg = e;
            if self.dirty && c.input(|i| i.viewport().close_requested()) {
                c.send_viewport_cmd(ViewportCommand::CancelClose)
            }
        }
        if !self.msg.is_empty() {
            Window::new("Сообщение")
                .collapsible(false)
                .resizable(false)
                .anchor(Align2::CENTER_BOTTOM, [0., -15.])
                .show(c, |u| {
                    u.label(&self.msg);
                    if u.button("Понятно").clicked() {
                        self.msg.clear()
                    }
                });
        }
    }
}
fn short(s: &str, n: usize) -> String {
    let mut v: String = s.chars().take(n).collect();
    if v.len() < s.len() {
        v.push('…')
    }
    v
}
fn primary(u: &mut Ui, p: Palette, t: &str) -> bool {
    u.add(
        Button::new(RichText::new(t).size(15.).color(if p.bg.r() < 120 {
            Color32::BLACK
        } else {
            Color32::WHITE
        }))
        .fill(p.ac)
        .corner_radius(9)
        .min_size(vec2(215., 39.)),
    )
    .clicked()
}
fn password(u: &mut Ui, s: &mut String, h: &str) {
    u.add(
        TextEdit::singleline(s)
            .password(true)
            .hint_text(h)
            .font(FontId::proportional(17.))
            .margin(Margin::same(9))
            .desired_width(295.),
    );
}
fn main() {
    if let Err(e) = run() {
        eprintln!("{e}");
        #[cfg(windows)]
        {
            #[link(name = "user32")]
            extern "system" {
                fn MessageBoxW(hwnd: usize, text: *const u16, title: *const u16, flags: u32)
                    -> i32;
            }
            let message: Vec<u16> = format!("Не удалось открыть приложение. {e}")
                .encode_utf16()
                .chain([0])
                .collect();
            let title: Vec<u16> = "ktilhuhu".encode_utf16().chain([0]).collect();
            // Both strings are NUL-terminated UTF-16 and remain live until the modal call returns.
            unsafe {
                MessageBoxW(0, message.as_ptr(), title.as_ptr(), 16);
            }
        }
    }
}
mod cpu;
mod desktop;
fn run() -> Result<(), String> {
    desktop::start()
}
fn open_app(c: &Context) -> Res<App> {
    let dir = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .ok_or("Нет каталога данных")?;
    let dir = std::path::PathBuf::from(dir).join("ktilhuhu");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let guard = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join("app.lock"))
        .map_err(|e| e.to_string())?;
    guard
        .try_lock()
        .map_err(|_| "База занята. Проверьте, не открыта ли программа в другом окне.")?;
    let mut app = App::init(c, Db::open(&dir.join("notes.sqlite3"))?)?;
    app._guard = Some(guard);
    Ok(app)
}
#[cfg(test)]
mod tests;

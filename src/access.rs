use super::*;
use egui::Key;
const LETTERS: [Key; 26] = [
    Key::A,
    Key::B,
    Key::C,
    Key::D,
    Key::E,
    Key::F,
    Key::G,
    Key::H,
    Key::I,
    Key::J,
    Key::K,
    Key::L,
    Key::M,
    Key::N,
    Key::O,
    Key::P,
    Key::Q,
    Key::R,
    Key::S,
    Key::T,
    Key::U,
    Key::V,
    Key::W,
    Key::X,
    Key::Y,
    Key::Z,
];
pub fn shortcut(c: &Context) -> Option<usize> {
    c.input(|i| {
        i.events.iter().find_map(|e| {
            if let Event::Key {
                key,
                physical_key,
                pressed: true,
                repeat: false,
                modifiers: m,
                ..
            } = e
            {
                if !m.ctrl || (!m.shift && !m.alt) || m.mac_cmd {
                    return None;
                }
                let idx = LETTERS
                    .iter()
                    .position(|k| *k == physical_key.unwrap_or(*key))?;
                Some(
                    idx + 26
                        * if m.shift && m.alt {
                            2
                        } else if m.alt {
                            1
                        } else {
                            0
                        },
                )
            } else {
                None
            }
        })
    })
}
impl App {
    pub fn record_key(&mut self, c: &Context) -> Res<()> {
        if let Some(key) = shortcut(c) {
            self.db
                .0
                .execute("INSERT OR REPLACE INTO prefs VALUES(11,?)", [key])
                .map_err(|e| e.to_string())?;
            self.combo = key;
            self.recording = false;
        }
        Ok(())
    }
    pub fn key_name(&self) -> String {
        format!(
            "Ctrl + {} + {:?}",
            ["Shift", "Alt", "Alt + Shift"][self.combo / 26],
            LETTERS[self.combo % 26]
        )
    }
    pub fn toggle_zone(&mut self, c: &Context) -> Res<()> {
        self.save()?;
        if self.zone {
            self.load(false)?
        } else {
            self.clear();
            self.unlocking = true;
            self.page = Page::Password(true, !self.configured[1]);
            self.info = false;
        }
        c.memory_mut(|m| m.data.clear());
        c.request_repaint();
        Ok(())
    }
}

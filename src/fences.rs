//! Hidden Markdown fence rows are padding, not editable lines.
//! All positions here are character offsets, like egui's TextBuffer.
use super::*;
use markdown::Span;

struct Block {
    whole: Span,
    body: Span,
    empty_rows: bool,
}

fn blocks(text: &str) -> impl Iterator<Item = Block> + '_ {
    let mut at = 0;
    let mut open = None;
    text.split_inclusive('\n').filter_map(move |line| {
        let start = at;
        at += line.chars().count();
        if !line.trim_start().starts_with("```") {
            return None;
        }
        let Some((head, body)) = open.take() else {
            open = Some((start, at));
            return None;
        };
        Some(Block {
            whole: head..at - usize::from(line.ends_with('\n')),
            body: body..start.saturating_sub(1).max(body),
            empty_rows: body == start,
        })
    })
}

// A click goes to the nearest code line. Arrow keys skip the hidden row
// in the direction of travel, so the caret can still leave the block.
fn visible(text: &str, at: usize, direction: i8) -> usize {
    for b in blocks(text) {
        if at < b.whole.start {
            break;
        }
        if at > b.whole.end {
            continue;
        }
        if at < b.body.start {
            return if direction < 0 && b.whole.start > 0 {
                b.whole.start - 1
            } else {
                b.body.start
            };
        }
        if at > b.body.end {
            return if direction > 0 && b.whole.end < text.chars().count() {
                b.whole.end + 1
            } else {
                b.body.end
            };
        }
        break;
    }
    at
}

pub fn snap(c: &Context, id: Id, text: &str, after: bool) {
    if !c.memory(|m| m.has_focus(id)) || !text.contains("```") {
        return;
    }
    let sel = markdown::selection(c, id, text);
    if !sel.is_empty() {
        return;
    }
    let direction = c.input(|i| {
        if !after {
            0
        } else if i.key_pressed(eg::Key::ArrowUp) || i.key_pressed(eg::Key::ArrowLeft) {
            -1
        } else if i.key_pressed(eg::Key::ArrowDown) || i.key_pressed(eg::Key::ArrowRight) {
            1
        } else {
            0
        }
    });
    let pos = visible(text, sel.start, direction);
    if pos != sel.start {
        markdown::cursor(c, id, pos..pos);
    }
}

// Guard at the buffer boundary too: a paste, a selection or several key
// events in one frame can bypass a simple Backspace key handler.
pub struct Guard<'a> {
    pub text: &'a mut String,
    pub blocked: bool,
}
impl TextBuffer for Guard<'_> {
    fn is_mutable(&self) -> bool {
        true
    }
    fn as_str(&self) -> &str {
        self.text
    }
    fn insert_text(&mut self, s: &str, at: usize) -> usize {
        if self.blocked || visible(self.text, at, 0) != at {
            return 0;
        }
        // An imported pair of adjacent fences has no content row yet.
        if blocks(self.text).any(|b| b.empty_rows && b.body.start == at) {
            self.text.insert_text("\n", at);
        }
        self.text.insert_text(s, at)
    }
    fn delete_char_range(&mut self, range: Span) {
        if self.blocked || range.is_empty() {
            return;
        }
        self.blocked = blocks(self.text).any(|b| {
            let outside = range.end < b.whole.start || range.start > b.whole.end;
            let inside = range.start >= b.body.start && range.end <= b.body.end;
            let entire = range.start <= b.whole.start && range.end >= b.whole.end;
            !(outside || inside || entire)
        });
        if !self.blocked {
            self.text.delete_char_range(range);
        }
    }
    fn replace_with(&mut self, s: &str) {
        // Undo and redo restore complete documents.
        self.text.replace_with(s);
    }
}

#[test]
fn replace_whole_block_but_not_one_marker() {
    let source = "до\n```rs\nпример\n```\nпосле";
    let block = blocks(source).next().unwrap();
    let mut value = source.to_owned();
    let mut buf = Guard {
        text: &mut value,
        blocked: false,
    };
    buf.delete_char_range(block.body.end - 2..block.whole.end);
    assert_eq!(buf.insert_text("вставка", block.body.end - 2), 0);
    assert_eq!(buf.as_str(), source);
    let mut buf = Guard {
        text: &mut value,
        blocked: false,
    };
    buf.delete_char_range(block.whole);
    buf.insert_text("текст", 3);
    assert_eq!(buf.as_str(), "до\nтекст\nпосле");

    let mut value = "```\n```".to_owned();
    let mut buf = Guard {
        text: &mut value,
        blocked: false,
    };
    buf.insert_text("код", 4);
    assert_eq!(buf.as_str(), "```\nкод\n```");
}

use super::*;

pub fn indent(s: &str) -> &str {
    &s[..s.len() - s.trim_start_matches([' ', '\t']).len()]
}
pub fn shallower(s: &str) -> &str {
    s.strip_prefix("  ")
        .or_else(|| s.strip_prefix([' ', '\t']))
        .unwrap_or(s)
}

pub struct Item {
    pub width: usize,
    pub check: Option<(usize, bool)>,
    pub offset: f32,
}

// Prefixes contain only ASCII. Keep their source positions intact for edits.
pub fn item(line: &str) -> Option<Item> {
    let ws = indent(line);
    let rest = &line[ws.len()..];
    let offset = ws
        .bytes()
        .map(|b| if b == b'\t' { 22. } else { 11. })
        .sum::<f32>();
    let marker = rest.strip_prefix(['-', '*', '+'])?;
    let gap = indent(marker);
    let start = ws.len() + 1 + gap.len();
    let tail = &line[start..];
    if let [b'[', state @ (b' ' | b'x' | b'X'), b']', ..] = tail.as_bytes() {
        let width = start + 3 + usize::from(tail[3..].starts_with([' ', '\t']));
        return Some(Item {
            width,
            check: Some((start + 1, *state != b' ')),
            offset,
        });
    }
    if gap.is_empty() {
        return None;
    }
    Some(Item {
        width: start,
        check: None,
        offset,
    })
}

pub fn pending(text: &str) -> bool {
    let mut code = false;
    text.lines().any(|line| {
        if line.trim_start().starts_with("```") {
            code = !code;
            return false;
        }
        !code
            && item(line)
                .and_then(|i| i.check)
                .is_some_and(|(_, done)| !done)
    })
}

pub fn continuation(line: &str) -> Option<(usize, String)> {
    let ws = indent(line);
    let rest = &line[ws.len()..];
    if let Some(i) = item(line) {
        let prefix = if i.check.is_some() {
            "- [ ] "
        } else {
            &rest[..2]
        };
        return Some((i.width, format!("{ws}{prefix}")));
    }
    if rest.starts_with("> ") {
        return Some((ws.len() + 2, format!("{ws}> ")));
    }
    let (number, _) = rest.split_once(". ")?;
    if !number.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some((
        ws.len() + number.len() + 2,
        format!("{ws}{}. ", number.parse::<usize>().ok()?.checked_add(1)?),
    ))
}

pub fn tab(c: &Context, id: Id, text: &mut String) -> bool {
    let Some(shift) = c.input(|i| {
        i.events.iter().find_map(|e| match e {
            Event::Key {
                key: eg::Key::Tab,
                pressed: true,
                modifiers,
                ..
            } if !modifiers.ctrl && !modifiers.alt => Some(modifiers.shift),
            _ => None,
        })
    }) else {
        return false;
    };
    let sel = markdown::selection(c, id, text);
    let a = markdown::byte(text, sel.start);
    let b = markdown::byte(text, sel.end);
    let from = text[..a].rfind('\n').map_or(0, |i| i + 1);
    let to = if b > a && text[..b].ends_with('\n') {
        b - 1
    } else {
        b + text[b..].find('\n').unwrap_or(text.len() - b)
    };
    let lines = &text[from..to];
    let in_code = text[..from]
        .lines()
        .filter(|l| l.trim_start().starts_with("```"))
        .count()
        % 2
        == 1;
    if in_code && sel.is_empty() {
        return false;
    }
    c.input_mut(|i| {
        i.events.retain(|e| {
            !matches!(
                e,
                Event::Key {
                    key: eg::Key::Tab,
                    pressed: true,
                    ..
                }
            )
        })
    });
    if lines.lines().any(|l| l.trim_start().starts_with("```")) {
        return false;
    }
    let mut changed = String::new();
    let mut first_cut = 0;
    for (n, line) in lines.split('\n').enumerate() {
        if n > 0 {
            changed.push('\n');
        }
        if shift {
            let new = shallower(line);
            if n == 0 {
                first_cut = line.len() - new.len();
            }
            changed.push_str(new);
        } else {
            changed.push_str("  ");
            changed.push_str(line);
        }
    }
    if changed == lines {
        return false;
    }
    let base = text[..from].chars().count();
    let end = base + changed.chars().count();
    let at = if shift {
        sel.start.saturating_sub(first_cut).max(base)
    } else {
        sel.start + 2
    };
    text.replace_range(from..to, &changed);
    markdown::cursor(c, id, if sel.is_empty() { at..at } else { base..end });
    true
}

// Feed edits through the text widget so Enter participates in undo.
pub fn enter(c: &Context, id: Id, line: &str, at: usize, at_end: bool) {
    let Some((width, prefix)) = continuation(line) else {
        return;
    };
    let empty = at_end && line.len() == width;
    let ws = indent(line);
    let replacement = if empty {
        markdown::cursor(c, id, at - width..at);
        if ws.is_empty() {
            String::new()
        } else {
            format!("{}{}", shallower(ws), &prefix[ws.len()..])
        }
    } else {
        format!("\n{prefix}")
    };
    c.input_mut(|i| {
        if let Some(ev) = i.events.iter_mut().find(|e| {
            matches!(
                e,
                Event::Key {
                    key: eg::Key::Enter,
                    pressed: true,
                    ..
                }
            )
        }) {
            if replacement.is_empty() {
                *ev = Event::Key {
                    key: eg::Key::Backspace,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                };
            } else {
                *ev = Event::Text(replacement);
            }
        }
    });
}

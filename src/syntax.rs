use super::*;
pub fn line(job: &mut text::LayoutJob, l: &str, p: Palette, o: Options) {
    let mut text = l;
    let mut first = true;
    let dark = p.bg.r() < 120;
    let accent = if dark { rgb(0xd3a4fd) } else { rgb(0x7837ab) };
    let literal = if dark { rgb(0x98d6a5) } else { rgb(0x197045) };
    let num = if dark { rgb(0xf6be78) } else { rgb(0x955217) };
    while !text.is_empty() {
        let ch = text.chars().next().unwrap();
        let (len, col) = if text.starts_with("//") || text.starts_with("# ") {
            (text.len(), p.dim)
        } else if ch == '"' || ch == '\'' {
            let mut slash = false;
            let mut end = text.len();
            for (i, t) in text.char_indices().skip(1) {
                if t == ch && !slash {
                    end = i + 1;
                    break;
                }
                slash = t == '\\' && !slash
            }
            (end, literal)
        } else if ch.is_alphanumeric() || ch == '_' || ch == '$' || text.starts_with("--") {
            let n = text
                .find(|v: char| !v.is_alphanumeric() && !"_-$".contains(v))
                .unwrap_or(text.len());
            let token = &text[..n];
            let col = if ch.is_ascii_digit() {
                num
            } else if token.starts_with("--") || ch == '$' || text[n..].starts_with('(') {
                p.ac
            } else if matches!(
                token,
                "fn" | "let"
                    | "pub"
                    | "mut"
                    | "async"
                    | "await"
                    | "def"
                    | "class"
                    | "for"
                    | "while"
                    | "import"
                    | "from"
                    | "if"
                    | "in"
                    | "else"
                    | "use"
                    | "return"
                    | "true"
                    | "false"
                    | "null"
                    | "const"
                    | "var"
                    | "function"
                    | "SELECT"
                    | "FROM"
                    | "WHERE"
                    | "sudo"
                    | "cargo"
                    | "rustc"
                    | "echo"
                    | "git"
            ) {
                accent
            } else {
                p.fg
            };
            (n, col)
        } else {
            (ch.len_utf8(), p.fg)
        };
        job.append(
            &text[..len],
            if first && o.hide { 13. } else { 0. },
            TextFormat {
                font_id: FontId::monospace(o.code),
                line_height: Some((o.size * o.spacing).max(o.code + 3.)),
                color: col,
                ..Default::default()
            },
        );
        text = &text[len..];
        first = false
    }
}

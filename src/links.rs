use super::*;
use egui::text_edit::TextEditOutput;

pub fn web(s: &str) -> bool {
    s.split_once("://").is_some_and(|(scheme, rest)| {
        (scheme.eq_ignore_ascii_case("https") || scheme.eq_ignore_ascii_case("http"))
            && !rest.starts_with(['/', '?', '#'])
            && !rest.is_empty()
            && !s
                .chars()
                .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    })
}

pub fn bare(s: &str) -> Option<&str> {
    let raw = s
        .split([' ', '\n', '\t', '\r', '<', '>', '"', '`'])
        .next()?;
    let mut url = raw.trim_end_matches(['.', ',', ';', ':', '!', '?', ']', '}', '»']);
    let excess = url
        .matches(')')
        .count()
        .saturating_sub(url.matches('(').count());
    for _ in 0..excess {
        if !url.ends_with(')') {
            break;
        }
        url = &url[..url.len() - 1];
    }
    web(url).then_some(url)
}

// Use the actual painted glyph, not the nearest insertion point: the latter
// also matches whitespace to the right of a link, especially in wide cells.
pub fn interact(u: &Ui, out: &TextEditOutput, p: Palette, visual: bool) {
    if !visual && !u.input(|i| i.modifiers.ctrl) {
        return;
    }
    let res = &out.response;
    let Some(pos) = res.hover_pos() else { return };
    let local = pos - out.galley_pos;
    let Some(row) = out
        .galley
        .rows
        .iter()
        .find(|r| r.rect.y_range().contains(local.y))
    else {
        return;
    };
    let Some(g) = row
        .glyphs
        .iter()
        .find(|g| g.pos.x <= local.x && local.x < g.max_x())
    else {
        return;
    };
    let job = &out.galley.job;
    let section = &job.sections[g.section_index as usize];
    if section.format.underline == Stroke::NONE || section.format.color != p.ac {
        return;
    }
    let span = section.byte_range.clone();
    let url = if span.start > 0
        && job.text[..span.start].ends_with('[')
        && job.text[span.end..].starts_with("](")
    {
        let Some((0, _, _, url)) = markdown::link_at(&job.text[span.start - 1..], Some(0)) else {
            return;
        };
        url
    } else {
        &job.text[span]
    };
    if !web(url) {
        return;
    }
    let rect = Rect::from_min_max(
        pos2(g.pos.x, row.rect.top()),
        pos2(g.max_x(), row.rect.bottom()),
    );
    let bounds = row
        .glyphs
        .iter()
        .filter(|v| v.section_index == g.section_index)
        .fold(rect, |r, v| r.union(v.logical_rect()));
    u.painter().rect_filled(
        bounds
            .translate(out.galley_pos.to_vec2())
            .expand2(vec2(2., 0.)),
        4,
        p.ac.gamma_multiply(0.14),
    );
    u.ctx().set_cursor_icon(CursorIcon::PointingHand);
    if !u.input(|i| i.pointer.any_down()) {
        egui::show_tooltip_at_pointer(u.ctx(), res.layer_id, res.id.with(g.section_index), |u| {
            u.set_max_width(390.);
            u.label(
                RichText::new(format!("{}  Открыть в браузере", ic::ARROW_SQUARE_OUT))
                    .color(p.ac)
                    .font(bold(13.)),
            );
            u.add(Label::new(RichText::new(url).color(p.fg).size(13.)).wrap());
        });
    }
    if res.clicked() && !u.input(|i| i.modifiers.shift || i.modifiers.alt) {
        u.ctx().open_url(OpenUrl::new_tab(url));
    }
}

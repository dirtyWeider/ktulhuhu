use super::*;
pub fn bar(c: &Context, p: Palette, locked: bool) {
    let bg = if locked { rgb(0x101b29) } else { p.bg };
    let fg = if locked { Color32::WHITE } else { p.fg };
    let maximized = c.input(|i| i.viewport().maximized.unwrap_or(false));
    TopBottomPanel::top("caption")
        .exact_height(31.)
        .frame(Frame::new().fill(bg))
        .show(c, |u| {
            let r = u.max_rect();
            let mut drag = r;
            drag.max.x -= 138.;
            let resp = u.interact(drag, Id::new("move-window"), Sense::click_and_drag());
            if resp.double_clicked() {
                c.send_viewport_cmd(ViewportCommand::Maximized(!maximized))
            } else if resp.drag_started_by(PointerButton::Primary) {
                c.send_viewport_cmd(ViewportCommand::StartDrag)
            }
            u.painter().text(
                drag.left_center() + vec2(13., 0.),
                Align2::LEFT_CENTER,
                "ktilhuhu",
                bold(12.),
                mix(bg, fg, 75),
            );
            for i in 0..3 {
                let b = Rect::from_min_size(
                    pos2(r.right() - (3 - i) as f32 * 46., r.top()),
                    vec2(46., 31.),
                );
                let res = u.interact(b, Id::new(("caption", i)), Sense::click());
                let close = res.hovered() && i == 2;
                if res.hovered() {
                    u.painter().rect_filled(
                        b,
                        0,
                        if close {
                            rgb(0xd73540)
                        } else {
                            mix(bg, fg, 14)
                        },
                    );
                }
                let pen = Stroke::new(1.2, if close { Color32::WHITE } else { fg });
                let m = b.center();
                match i {
                    0 => {
                        u.painter()
                            .line_segment([m - vec2(5., 0.), m + vec2(5., 0.)], pen);
                    }
                    1 => {
                        let two = [vec2(1.5, -1.5), vec2(-1.5, 1.5)];
                        for delta in if maximized {
                            &two[..]
                        } else {
                            &[Vec2::ZERO][..]
                        } {
                            u.painter().rect(
                                Rect::from_center_size(
                                    m + *delta,
                                    Vec2::splat(if maximized { 9. } else { 10. }),
                                ),
                                1,
                                if res.hovered() { mix(bg, fg, 14) } else { bg },
                                pen,
                                StrokeKind::Inside,
                            );
                        }
                    }
                    _ => {
                        for x in [-5., 5.] {
                            u.painter()
                                .line_segment([m - vec2(x, 5.), m + vec2(x, 5.)], pen);
                        }
                    }
                }
                if res.clicked() {
                    c.send_viewport_cmd(match i {
                        0 => ViewportCommand::Minimized(true),
                        1 => ViewportCommand::Maximized(!maximized),
                        _ => ViewportCommand::Close,
                    })
                }
            }
        });
}

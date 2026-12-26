use super::*;

#[derive(Default)]
pub struct Feedback {
    pending: Option<Id>,
    last: Option<(Instant, Option<Id>, bool)>,
}
impl Feedback {
    // The OS write happens after egui finishes drawing the frame.
    pub fn from_block(&mut self, button: Id) {
        self.pending = Some(button);
    }

    pub fn dispatch(
        &mut self,
        commands: &mut Vec<OutputCommand>,
        mut write: impl FnMut(&str) -> bool,
    ) -> bool {
        let mut result = None;
        commands.retain(|cmd| {
            if let OutputCommand::CopyText(text) = cmd {
                result = Some(!text.is_empty() && !text.contains('\0') && write(text));
                false
            } else {
                true
            }
        });
        let source = self.pending.take();
        if let Some(ok) = result {
            self.last = Some((Instant::now(), source, ok));
        }
        result.is_some()
    }

    pub fn status(&self, button: Id) -> Option<bool> {
        self.last
            .filter(|(_, id, _)| *id == Some(button))
            .map(|(_, _, ok)| ok)
    }

    pub fn show(&mut self, c: &Context, p: Palette) {
        let Some((at, _, ok)) = self.last else { return };
        let duration = Duration::from_millis(if ok { 1600 } else { 3200 });
        let Some(remaining) = duration.checked_sub(at.elapsed()) else {
            self.last = None;
            return;
        };
        c.request_repaint_after(remaining);
        let painter = c.layer_painter(LayerId::new(Order::Tooltip, Id::new("clipboard-status")));
        let center = c.available_rect().center_bottom() - vec2(0., 92.);
        let (symbol, message) = if ok {
            (ic::CHECK_CIRCLE, "Скопировано")
        } else {
            (ic::WARNING, "Не удалось скопировать")
        };
        let text = painter.layout_no_wrap(message.into(), bold(14.), p.fg);
        let r = Rect::from_center_size(center, vec2(text.size().x + 60., 38.));
        painter.rect(
            r,
            18,
            mix(p.bg, p.fg, 10),
            Stroke::new(1., mix(p.bg, p.fg, 22)),
            StrokeKind::Inside,
        );
        painter.text(
            r.left_center() + vec2(21., 0.),
            Align2::CENTER_CENTER,
            symbol,
            FontId::proportional(19.),
            if ok { p.ac } else { p.fg },
        );
        painter.galley(r.left_center() + vec2(37., -text.size().y / 2.), text, p.fg);
    }
}

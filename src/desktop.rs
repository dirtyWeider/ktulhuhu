use super::{cpu::Painter, open_app, App};
use std::{
    num::NonZeroU32,
    sync::Arc,
    time::{Duration, Instant},
};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Icon, Window, WindowId},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
struct Desktop {
    window: Arc<Window>,
    surface: softbuffer::Surface<Arc<Window>, Arc<Window>>,
    ctx: egui::Context,
    input: egui_winit::State,
    painter: Painter,
    app: App,
    clipboard: Option<arboard::Clipboard>,
    next: Option<Instant>,
    closing: bool,
    edge: Option<winit::window::ResizeDirection>,
}
impl Desktop {
    fn new(el: &ActiveEventLoop) -> Result<Self> {
        let icon = image::load_from_memory(include_bytes!("../icon.png"))?.into_rgba8();
        let attr = Window::default_attributes()
            .with_title("ktilhuhu")
            .with_decorations(false)
            .with_window_icon(Some(Icon::from_rgba(icon.into_raw(), 256, 256)?))
            .with_inner_size(LogicalSize::new(1240., 780.))
            .with_min_inner_size(LogicalSize::new(950., 600.));
        let window = Arc::new(el.create_window(attr)?);
        let display = softbuffer::Context::new(window.clone())?;
        let surface = softbuffer::Surface::new(&display, window.clone())?;
        let ctx = egui::Context::default();
        let input = egui_winit::State::new(
            ctx.clone(),
            egui::ViewportId::ROOT,
            &*window,
            Some(window.scale_factor() as f32),
            window.theme(),
            None,
        );
        let app = open_app(&ctx)?;
        if app.options.icon != 0 {
            let im = super::prefs::logo_bytes(app.options.icon);
            window.set_window_icon(Some(Icon::from_rgba(im.into_raw(), 256, 256)?));
        }
        window.request_redraw();
        Ok(Self {
            window,
            surface,
            ctx,
            input,
            painter: Painter::default(),
            app,
            clipboard: None,
            next: None,
            closing: false,
            edge: None,
        })
    }
    fn frame(&mut self) -> Result<()> {
        self.next = None;
        let size = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        self.surface.resize(w, h)?;
        let mut raw = self.input.take_egui_input(&self.window);
        raw.viewports
            .get_mut(&egui::ViewportId::ROOT)
            .unwrap()
            .maximized = Some(self.window.is_maximized());
        let previous_icon = self.app.options.icon;
        let mut output = self.ctx.run(raw, |c| self.app.update(c));
        use egui::ViewportCommand as Cmd;
        for cmd in &output.viewport_output[&egui::ViewportId::ROOT].commands {
            match cmd {
                Cmd::StartDrag => {
                    let _ = self.window.drag_window();
                }
                Cmd::Minimized(v) => self.window.set_minimized(*v),
                Cmd::Maximized(v) => self.window.set_maximized(*v),
                Cmd::Close => match self.app.save() {
                    Ok(()) => self.closing = true,
                    Err(e) => self.app.msg = e,
                },
                _ => {}
            }
        }
        if let Some(edge) = self.edge {
            output.platform_output.cursor_icon = match edge {
                winit::window::ResizeDirection::North | winit::window::ResizeDirection::South => {
                    egui::CursorIcon::ResizeVertical
                }
                winit::window::ResizeDirection::East | winit::window::ResizeDirection::West => {
                    egui::CursorIcon::ResizeHorizontal
                }
                winit::window::ResizeDirection::NorthWest
                | winit::window::ResizeDirection::SouthEast => egui::CursorIcon::ResizeNwSe,
                _ => egui::CursorIcon::ResizeNeSw,
            };
        }
        if self.app.options.icon != previous_icon {
            let im = super::prefs::logo_bytes(self.app.options.icon);
            self.window
                .set_window_icon(Some(Icon::from_rgba(im.into_raw(), 256, 256)?));
        }
        if self
            .app
            .tools
            .feedback
            .dispatch(&mut output.platform_output.commands, |text| {
                if self.clipboard.is_none() {
                    self.clipboard = arboard::Clipboard::new().ok();
                }
                self.clipboard
                    .as_mut()
                    .is_some_and(|clipboard| clipboard.set_text(text).is_ok())
            })
        {
            self.window.request_redraw();
        }
        self.input
            .handle_platform_output(&self.window, std::mem::take(&mut output.platform_output));
        let delay = output.viewport_output[&egui::ViewportId::ROOT].repaint_delay;
        let mut buffer = self.surface.buffer_mut()?;
        self.painter
            .paint(&self.ctx, output, w.get(), h.get(), &mut buffer);
        buffer.present()?;
        if delay != Duration::MAX {
            self.next = Instant::now().checked_add(delay.max(Duration::from_millis(12)))
        }
        Ok(())
    }
}
#[derive(Default)]
struct Handler {
    desk: Option<Desktop>,
    error: Option<String>,
}
impl ApplicationHandler for Handler {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.desk.is_none() {
            match Desktop::new(el) {
                Ok(d) => self.desk = Some(d),
                Err(e) => {
                    self.error = Some(e.to_string());
                    el.exit()
                }
            }
        }
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(d) = self.desk.as_mut() else { return };
        use winit::window::ResizeDirection::*;
        match &event {
            WindowEvent::CursorMoved { position, .. } => {
                let s = d.window.inner_size();
                let b = d.window.scale_factor() * 5.;
                let x = if position.x < b {
                    -1
                } else if position.x > s.width as f64 - b {
                    1
                } else {
                    0
                };
                let y = if position.y < b {
                    -1
                } else if position.y > s.height as f64 - b {
                    1
                } else {
                    0
                };
                d.edge = if d.window.is_maximized() {
                    None
                } else {
                    match (x, y) {
                        (-1, -1) => Some(NorthWest),
                        (1, -1) => Some(NorthEast),
                        (-1, 1) => Some(SouthWest),
                        (1, 1) => Some(SouthEast),
                        (0, -1) => Some(North),
                        (0, 1) => Some(South),
                        (-1, 0) => Some(West),
                        (1, 0) => Some(East),
                        _ => None,
                    }
                };
            }
            WindowEvent::CursorLeft { .. } => d.edge = None,
            WindowEvent::MouseInput {
                state: winit::event::ElementState::Pressed,
                button: winit::event::MouseButton::Left,
                ..
            } => {
                if let Some(edge) = d.edge {
                    let _ = d.window.drag_resize_window(edge);
                    return;
                }
            }
            _ => {}
        }
        match event {
            WindowEvent::CloseRequested => match d.app.save() {
                Ok(()) => el.exit(),
                Err(e) => {
                    d.app.msg = e;
                    d.window.request_redraw();
                }
            },
            WindowEvent::RedrawRequested => {
                if let Err(e) = d.frame() {
                    self.error = Some(e.to_string());
                    el.exit()
                } else if d.closing {
                    el.exit()
                }
            }
            _ => {
                let response = d.input.on_window_event(&d.window, &event);
                if response.repaint
                    || matches!(
                        event,
                        WindowEvent::Resized(_)
                            | WindowEvent::ScaleFactorChanged { .. }
                            | WindowEvent::Occluded(false)
                    )
                {
                    d.window.request_redraw();
                }
            }
        }
    }
    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        el.set_control_flow(ControlFlow::Wait);
        if let Some(d) = &mut self.desk {
            if let Some(t) = d.next {
                if t <= Instant::now() {
                    d.next = None;
                    d.window.request_redraw()
                } else {
                    el.set_control_flow(ControlFlow::WaitUntil(t))
                }
            }
        }
    }
}
pub fn start() -> std::result::Result<(), String> {
    let mut handler = Handler::default();
    EventLoop::new()
        .map_err(|e| e.to_string())?
        .run_app(&mut handler)
        .map_err(|e| e.to_string())?;
    if let Some(e) = handler.error {
        Err(e)
    } else {
        Ok(())
    }
}

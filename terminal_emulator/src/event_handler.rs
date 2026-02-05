use crate::terminal::Terminal;
use winit::{
    application::ApplicationHandler,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, EventLoop},
    window::{Window, WindowAttributes},
};

pub struct Application {
    terminal: Option<Terminal>,
    cols: usize,
    rows: usize,
    cell_width: f32,
    cell_height: f32,
}

impl Application {
    pub fn new() -> Self {
        Self { terminal: None, cols: 80, rows: 24, cell_width: 10.0, cell_height: 20.0 }
    }

    pub fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let event_loop = EventLoop::new()?;

        let mut app_state = AppState { app: self, window: None };

        event_loop.run_app(&mut app_state)?;

        Ok(())
    }
}

struct AppState {
    app: Application,
    window: Option<Window>,
}

impl ApplicationHandler for AppState {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let window_attrs = WindowAttributes::default()
            .with_title("Terminal Emulator")
            .with_inner_size(winit::dpi::PhysicalSize::new(
                self.app.cols as f32 * self.app.cell_width,
                self.app.rows as f32 * self.app.cell_height,
            ));

        if let Ok(window) = event_loop.create_window(window_attrs) {
            // Initialize terminal
            self.app.terminal = match Terminal::new(self.app.cols, self.app.rows, None) {
                Ok(t) => Some(t),
                Err(e) => {
                    eprintln!("Failed to create terminal: {}", e);
                    return;
                },
            };

            self.window = Some(window);
            println!("Terminal emulator started. Press Ctrl+C to exit.");
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        _window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        match event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
            },
            WindowEvent::Resized(physical_size) => {
                let new_cols = (physical_size.width as f32 / self.app.cell_width).floor() as usize;
                let new_rows =
                    (physical_size.height as f32 / self.app.cell_height).floor() as usize;

                if new_cols != self.app.cols || new_rows != self.app.rows {
                    self.app.cols = new_cols;
                    self.app.rows = new_rows;
                    if let Some(term) = &self.app.terminal {
                        term.resize(new_cols, new_rows);
                        println!("Terminal resized to {}x{}", new_cols, new_rows);
                    }
                }
            },
            WindowEvent::KeyboardInput { event, .. } => {
                if event.state == winit::event::ElementState::Pressed {
                    if let Some(term) = &self.app.terminal {
                        handle_key_event(event, term);
                    }
                }
            },
            _ => {},
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }
}

fn handle_key_event(event: winit::event::KeyEvent, terminal: &Terminal) {
    use winit::keyboard::NamedKey;

    let bytes = match event.logical_key {
        winit::keyboard::Key::Named(NamedKey::Enter) => b"\r".to_vec(),
        winit::keyboard::Key::Named(NamedKey::Tab) => b"\t".to_vec(),
        winit::keyboard::Key::Named(NamedKey::Backspace) => b"\x7f".to_vec(),
        winit::keyboard::Key::Named(NamedKey::Escape) => b"\x1b".to_vec(),
        winit::keyboard::Key::Character(c) => c.as_str().as_bytes().to_vec(),
        _ => return,
    };

    terminal.send_input(bytes);
}

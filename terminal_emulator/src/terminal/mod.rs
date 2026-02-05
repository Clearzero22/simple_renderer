use alacritty_terminal::event::{Event, EventListener, WindowSize};
use alacritty_terminal::event_loop::{EventLoop, Msg};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::sync::FairMutex;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::tty;
use std::path::PathBuf;
use std::sync::Arc;
use std::thread::JoinHandle;

/// Simple size info for terminal creation
#[derive(Debug, Clone, Copy)]
pub struct TerminalSize {
    pub columns: usize,
    pub lines: usize,
}

impl Dimensions for TerminalSize {
    fn total_lines(&self) -> usize {
        self.lines
    }

    fn screen_lines(&self) -> usize {
        self.lines
    }

    fn columns(&self) -> usize {
        self.columns
    }
}

pub struct Terminal {
    term: Arc<FairMutex<Term<MyEventListener>>>,
    event_tx: alacritty_terminal::event_loop::EventLoopSender,
    _io_thread:
        JoinHandle<(EventLoop<tty::Pty, MyEventListener>, alacritty_terminal::event_loop::State)>,
}

pub struct MyEventListener;

impl EventListener for MyEventListener {
    fn send_event(&self, _event: Event) {
        // Events will be handled externally in a full implementation
    }
}

impl Terminal {
    pub fn new(
        cols: usize,
        rows: usize,
        working_dir: Option<PathBuf>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let config = Config::default();

        let size = TerminalSize { columns: cols, lines: rows };
        let term = Term::new(config, &size, MyEventListener);

        let term = Arc::new(FairMutex::new(term));

        let window_size = WindowSize {
            num_lines: rows as u16,
            num_cols: cols as u16,
            cell_width: 0,
            cell_height: 0,
        };

        let mut pty_options = tty::Options::default();
        if let Some(dir) = working_dir {
            pty_options.working_directory = Some(dir);
        }

        let pty = tty::new(&pty_options, window_size, 0)?;

        let event_loop = EventLoop::new(
            Arc::clone(&term),
            MyEventListener,
            pty,
            true,  // drain_on_exit
            false, // ref_test
        )?;

        let event_tx = event_loop.channel();

        // Spawn the I/O thread (consumes event_loop)
        let io_thread = event_loop.spawn();

        Ok(Self { term, event_tx, _io_thread: io_thread })
    }

    pub fn term(&self) -> &Arc<FairMutex<Term<MyEventListener>>> {
        &self.term
    }

    pub fn send_input(&self, bytes: Vec<u8>) {
        let _ = self.event_tx.send(Msg::Input(bytes.into()));
    }

    pub fn resize(&self, cols: usize, rows: usize) {
        let _ = self.event_tx.send(Msg::Resize(WindowSize {
            num_lines: rows as u16,
            num_cols: cols as u16,
            cell_width: 0,
            cell_height: 0,
        }));
    }
}

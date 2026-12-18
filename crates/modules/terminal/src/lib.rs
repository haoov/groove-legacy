//! A terminal: a reader thread feeds the grid, a writer thread owns the PTY's input.

mod bash;
mod color;
mod commands;
mod lines;
mod listener;
mod marks;
mod mouse;
mod reader;
mod screen;
mod select;
mod shed;
mod size;
mod writer;

#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use alacritty_terminal::grid::Scroll;
use alacritty_terminal::selection::Selection;
use alacritty_terminal::term::{Config, Term, TermMode};
pub use bash::{Rc, bash};
pub use commands::{KEPT, Run, Told};
pub use groove_exec::pty::PtySpec;
pub use groove_exec::{Error, Result};
use groove_types::Revision;
pub use groove_types::{AnsiPalette, Screen, ScreenCell};
pub use lines::Shape;
pub use select::Select;

use commands::Commands;
use groove_sync::lock;
use listener::Listener;
use mouse::{DRAGGING, LEFT, WHEEL_DOWN, WHEEL_UP, report};
use size::Size;
use writer::Op;

/// What the owner hears from the reader thread.
pub struct Hooks {
    /// The grid changed. Called once per chunk of bytes.
    pub on_damage: Box<dyn Fn() + Send + Sync>,
    /// The child exited with this code. Called once, after the last bytes.
    pub on_exit: Box<dyn FnOnce(u32) + Send>,
}

pub struct Terminal {
    term: Arc<Mutex<Term<Listener>>>,
    ops: Sender<Op>,
    pid: Option<u32>,
    size: Arc<Size>,
    palette: Arc<Mutex<AnsiPalette>>,
    held: Mutex<Option<Selection>>,
    commands: Arc<Mutex<Commands>>,
    shed: Arc<shed::Shed>,
    revision: Arc<AtomicU64>,
}

impl Terminal {
    pub async fn spawn(spec: PtySpec, palette: AnsiPalette, hooks: Hooks) -> Result<Self> {
        match tokio::task::spawn_blocking(move || Self::start(spec, palette, hooks)).await {
            Ok(started) => started,
            Err(e) => Err(Error::Pty(e.to_string())),
        }
    }

    fn start(spec: PtySpec, palette: AnsiPalette, hooks: Hooks) -> Result<Self> {
        let size = Arc::new(Size::new(spec.cols, spec.rows));
        let spawned = groove_exec::pty::spawn(spec)?;
        let pid = spawned.pty.pid();
        let ops = writer::start(spawned.pty)?;
        let palette = Arc::new(Mutex::new(palette));
        let listener = Listener::new(ops.clone(), size.clone(), palette.clone());
        let term = Term::new(Config::default(), &size.dims(), listener);
        let term = Arc::new(Mutex::new(term));
        let commands = Arc::new(Mutex::new(Commands::default()));
        let revision = Arc::new(AtomicU64::new(Revision::next().get()));
        let shed = Arc::new(shed::Shed::default());
        let fed = (
            term.clone(),
            commands.clone(),
            shed.clone(),
            revision.clone(),
        );
        reader::start(spawned.reader, spawned.child, fed, hooks)?;
        Ok(Self {
            term,
            ops,
            pid,
            size,
            palette,
            held: Mutex::new(None),
            commands,
            shed,
            revision,
        })
    }

    /// Queues bytes for the PTY. Returns at once; the writer thread delivers them in order.
    pub fn write(&self, bytes: &[u8]) -> Result<()> {
        self.send(Op::Write(bytes.to_vec()))
    }

    /// The grid now, the PTY through the writer thread.
    pub fn resize(&self, cols: u16, rows: u16) -> Result<()> {
        if self.size.get() == (cols, rows) {
            return Ok(());
        }
        self.size.set(cols, rows);
        lock(&self.term).resize(self.size.dims());
        self.shed.moved();
        self.moved();
        self.send(Op::Resize { cols, rows })
    }

    /// Moves each time its lines, its cursor or its selection change.
    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Relaxed)
    }

    fn moved(&self) {
        self.revision
            .store(Revision::next().get(), Ordering::Relaxed);
    }

    pub fn size(&self) -> (u16, u16) {
        self.size.get()
    }

    pub fn screen(&self) -> Screen {
        self.apply();
        let palette = *lock(&self.palette);
        screen::snapshot(&lock(&self.term), &palette)
    }

    /// The folder, the branch and the last command the shell last reported.
    pub fn told(&self) -> Told {
        lock(&self.commands).told.clone()
    }

    /// The shell's `KUBECONFIG` at its last prompt; empty when unset, `None` before any prompt.
    pub fn kubeconfig(&self) -> Option<String> {
        lock(&self.commands).kubeconfig.clone()
    }

    /// The commands that ended so far.
    pub fn runs(&self) -> u64 {
        lock(&self.commands).runs
    }

    /// A marked command runs.
    pub fn running(&self) -> bool {
        lock(&self.commands).running()
    }

    /// The row in sight the prompt starts on, while the shell waits on a line.
    pub fn prompt_from(&self) -> Option<usize> {
        let term = lock(&self.term);
        lock(&self.commands).prompt_from(&term)
    }

    /// The commands sent to the agent that ended since the last call.
    pub fn take_sent(&self) -> Vec<Run> {
        std::mem::take(&mut lock(&self.commands).sent)
    }

    /// The colours the next screen and the next colour query read.
    pub fn recolor(&self, palette: AnsiPalette) {
        *lock(&self.palette) = palette;
        self.shed.moved();
        self.moved();
    }

    /// Whether the program in it reads the mouse itself.
    pub fn reads_mouse(&self) -> bool {
        lock(&self.term).mode().intersects(TermMode::MOUSE_MODE)
    }

    /// The wheel at `cell`: to a program that reads the mouse, else the held lines scroll.
    pub fn wheel(&self, lines: i32, cell: (usize, usize)) -> Result<()> {
        if lines == 0 {
            return Ok(());
        }
        let mut term = lock(&self.term);
        let mode = *term.mode();
        if mode.intersects(TermMode::MOUSE_MODE) {
            drop(term);
            let button = match lines > 0 {
                true => WHEEL_UP,
                false => WHEEL_DOWN,
            };
            let sgr = mode.contains(TermMode::SGR_MOUSE);
            let one = report(button, cell, true, sgr);
            return self.write(&one.repeat(lines.unsigned_abs() as usize));
        }
        if !mode.contains(TermMode::ALT_SCREEN) {
            term.scroll_display(Scroll::Delta(lines));
            drop(term);
            self.moved();
        }
        Ok(())
    }

    /// The left button at a cell, for the program that reads the mouse to answer.
    pub fn click(&self, cell: (usize, usize), pressed: bool) -> Result<()> {
        let mode = *lock(&self.term).mode();
        if !mode.intersects(TermMode::MOUSE_MODE) {
            return Ok(());
        }
        let sgr = mode.contains(TermMode::SGR_MOUSE);
        self.write(&report(LEFT, cell, pressed, sgr))
    }

    /// The pointer moved with the button down, for a program that asked for motion.
    pub fn drag(&self, cell: (usize, usize)) -> Result<()> {
        let mode = *lock(&self.term).mode();
        if !mode.intersects(TermMode::MOUSE_DRAG | TermMode::MOUSE_MOTION) {
            return Ok(());
        }
        let sgr = mode.contains(TermMode::SGR_MOUSE);
        self.write(&report(LEFT + DRAGGING, cell, true, sgr))
    }

    /// Text typed at the child, wrapped when it asked for bracketed paste.
    pub fn paste(&self, text: &str) -> Result<()> {
        let bracketed = lock(&self.term).mode().contains(TermMode::BRACKETED_PASTE);
        let text = text.replace('\r', "").replace('\n', "\r");
        match bracketed {
            true => self.write(format!("\x1b[200~{text}\x1b[201~").as_bytes()),
            false => self.write(text.as_bytes()),
        }
    }

    /// Asks the child to end with SIGTERM, even when its input is blocked. The exit hook fires when it has.
    pub fn terminate(&self) -> Result<()> {
        match self.pid {
            Some(pid) => groove_exec::pty::terminate(pid),
            None => Ok(()),
        }
    }

    fn send(&self, op: Op) -> Result<()> {
        self.ops
            .send(op)
            .map_err(|_| Error::Pty("the terminal is closed".into()))
    }
}

impl fmt::Debug for Terminal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (cols, rows) = self.size.get();
        write!(f, "Terminal({cols}x{rows})")
    }
}

//! A terminal: a reader thread feeds the grid, a writer thread owns the PTY's input.

mod bash;
mod color;
mod commands;
mod listener;
mod marks;
mod mouse;
mod reader;
mod screen;
mod size;
mod writer;

#[cfg(test)]
mod tests;

use std::fmt;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::{Config, Term, TermMode};
pub use bash::{Rc, bash};
pub use commands::{KEPT, Run, Told};
pub use groove_exec::pty::PtySpec;
pub use groove_exec::{Error, Result};
pub use groove_types::{AnsiPalette, Screen, ScreenCell};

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
        let fed = (term.clone(), commands.clone());
        reader::start(spawned.reader, spawned.child, fed, hooks)?;
        Ok(Self {
            term,
            ops,
            pid,
            size,
            palette,
            held: Mutex::new(None),
            commands,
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
        self.send(Op::Resize { cols, rows })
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

    /// The rows stand against the foot: the main screen, not scrolled back.
    pub fn anchored(&self) -> bool {
        let term = lock(&self.term);
        !term.mode().contains(TermMode::ALT_SCREEN) && term.grid().display_offset() == 0
    }

    /// The colours the next screen and the next colour query read.
    pub fn recolor(&self, palette: AnsiPalette) {
        *lock(&self.palette) = palette;
    }

    /// Whether the program in it reads the mouse itself.
    pub fn reads_mouse(&self) -> bool {
        lock(&self.term).mode().intersects(TermMode::MOUSE_MODE)
    }

    /// A selection begun at a cell: one press, one word, or one line.
    pub fn select_from(&self, cell: (usize, usize), kind: Select) {
        let mut held = lock(&self.held);
        let mut term = lock(&self.term);
        let side = alacritty_terminal::index::Side::Left;
        let one = Selection::new(kind.own(), point(&term, cell), side);
        term.selection = Some(one.clone());
        *held = Some(one);
    }

    /// The selection carried to another cell.
    pub fn select_to(&self, cell: (usize, usize)) {
        self.apply();
        let mut held = lock(&self.held);
        let mut term = lock(&self.term);
        let to = point(&term, cell);
        if let Some(one) = term.selection.as_mut() {
            one.update(to, alacritty_terminal::index::Side::Right);
        }
        *held = term.selection.clone();
    }

    /// The grid's selection, which scrolls with its text, kept; put back when a repaint drops it.
    fn apply(&self) {
        let mut held = lock(&self.held);
        let mut term = lock(&self.term);
        match &term.selection {
            Some(now) => *held = Some(now.clone()),
            None => term.selection = held.clone(),
        }
    }

    /// What is selected, or nothing at all.
    pub fn selected(&self) -> Option<String> {
        self.apply();
        lock(&self.term)
            .selection_to_string()
            .filter(|one| !one.is_empty())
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

/// What one press begins: the cells it crosses, the word under it, or its lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Select {
    Cells,
    Word,
    Line,
}

impl Select {
    fn own(self) -> SelectionType {
        match self {
            Select::Cells => SelectionType::Simple,
            Select::Word => SelectionType::Semantic,
            Select::Line => SelectionType::Lines,
        }
    }
}

/// A cell of the grid as a point of it, the lines it holds above included.
fn point<L: EventListener>(term: &Term<L>, cell: (usize, usize)) -> Point {
    let scrolled = term.grid().display_offset() as i32;
    let row = cell.1 as i32 - scrolled;
    let col = cell.0.min(term.columns().saturating_sub(1));
    Point::new(Line(row), Column(col))
}

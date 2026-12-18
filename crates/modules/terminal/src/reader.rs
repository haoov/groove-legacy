//! The thread that reads the pty into the grid.

use std::io::{ErrorKind, Read};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::Processor;
use groove_exec::pty::PtyChild;
use groove_types::Revision;

use crate::commands::Commands;
use crate::listener::Listener;
use crate::marks::Scanner;
use crate::shed::Shed;
use crate::{Hooks, Result, lock};

const BUFFER: usize = 16 * 1024;

/// The grid, the commands its marks build, the lines it shed, and the revision each chunk moves.
type Fed = (
    Arc<Mutex<Term<Listener>>>,
    Arc<Mutex<Commands>>,
    Arc<Shed>,
    Arc<AtomicU64>,
);

/// The reader thread: bytes to the grid, one damage call per chunk, the exit code last.
pub(crate) fn start(
    mut reader: Box<dyn Read + Send>,
    child: PtyChild,
    (term, commands, shed, revision): Fed,
    hooks: Hooks,
) -> Result<()> {
    std::thread::Builder::new()
        .name("terminal-reader".into())
        .spawn(move || {
            let mut parser: Processor = Processor::new();
            let mut scanner = Scanner::default();
            let mut buf = [0u8; BUFFER];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => break,
                    Ok(n) => {
                        let mut grid = lock(&term);
                        let before = shed.open(&mut grid, &buf[..n]);
                        let mut from = 0;
                        for (at, mark) in scanner.scan(&buf[..n]) {
                            parser.advance(&mut *grid, &buf[from..at]);
                            let mut marked = lock(&commands);
                            marked.printed(&buf[from..at]);
                            marked.mark(mark, &mut grid);
                            from = at;
                        }
                        parser.advance(&mut *grid, &buf[from..n]);
                        lock(&commands).printed(&buf[from..n]);
                        shed.close(&mut grid, (&buf[..n], before));
                        drop(grid);
                        revision.store(Revision::next().get(), Ordering::Relaxed);
                        (hooks.on_damage)();
                    }
                    Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                    Err(_) => break,
                }
            }
            let code = child.wait().unwrap_or(1);
            (hooks.on_exit)(code);
        })?;
    Ok(())
}

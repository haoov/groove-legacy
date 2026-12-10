//! The thread that reads the pty into the grid.

use std::io::{ErrorKind, Read};
use std::sync::{Arc, Mutex};

use alacritty_terminal::term::Term;
use alacritty_terminal::vte::ansi::Processor;
use groove_exec::pty::PtyChild;

use crate::commands::Commands;
use crate::listener::Listener;
use crate::marks::Scanner;
use crate::{Hooks, Result, lock};

const BUFFER: usize = 16 * 1024;

/// The grid and the commands its marks build.
type Fed = (Arc<Mutex<Term<Listener>>>, Arc<Mutex<Commands>>);

/// The reader thread: bytes to the grid, one damage call per chunk, the exit code last.
pub(crate) fn start(
    mut reader: Box<dyn Read + Send>,
    child: PtyChild,
    (term, commands): Fed,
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
                        drop(grid);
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

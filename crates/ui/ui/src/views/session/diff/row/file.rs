//! The file view's marks: the buffer's lines as they stand now.

use std::ops::Range;

use groove_controllers::AppState;
use groove_controllers::workspace_service::{Block, display_of};

use super::{Marks, Outline, caret, columns_in, edited, held_in, matched, occurs, standing};
use crate::Ui;
use crate::views::session::diff::blocks;
use crate::views::session::diff::shown::Line;

/// One line of the open buffer: its text as kept under its id, and what it draws besides.
pub(in crate::views::session::diff) struct Filed {
    pub(in crate::views::session::diff) line: Line,
    pub(in crate::views::session::diff) at: usize,
    pub(in crate::views::session::diff) marks: Marks,
}

/// The lines of the buffer in `lines`, marked where the file's change touched them; no text copied.
pub(in crate::views::session::diff) fn filed(
    app: &AppState,
    ui: &Ui,
    lines: Range<usize>,
) -> Vec<Filed> {
    let Some(editor) = edited(app, ui) else {
        return Vec::new();
    };
    let buffer = editor.buffer;
    let caret = caret(ui, buffer);
    let doc = buffer.document();
    let shown = ui.session.coded().shown.of(doc, lines.clone());
    let width = doc.indent().width();
    let hunked = editor.file.map(|file| &file.hunked);
    let (blocks, folded) = (blocks::of(app, ui), blocks::folded(app, ui));
    let guides = blocks::guides(&blocks, lines.clone());
    let word = ui.session.word.as_deref();
    let first = lines.start;
    lines
        .zip(shown)
        .map(|(at, line)| {
            let text = line.typed();
            let marks = Marks {
                caret: caret
                    .filter(|on| on.line == at)
                    .map(|on| display_of(text, on.column, width)),
                held: held_in(buffer, ui, (at, text)),
                mark: hunked.and_then(|one| one.marks.get(&(at as u32)).copied()),
                words: columns_in(
                    hunked.and_then(|one| one.words.new.get(&(at as u32))),
                    text,
                    width,
                ),
                found: matched(ui, at, text, width),
                standing: standing(ui, at, text, width),
                faults: faulted(app, &editor.path, (at, text, width)),
                outline: outlined((&blocks, &folded), word, (at, text, width))
                    .guided(&guides[at - first]),
            };
            Filed { line, at, marks }
        })
        .collect()
}

/// What the file view draws about line `at` besides its text.
fn outlined(
    (blocks, folded): (&[Block], &[Block]),
    word: Option<&str>,
    (at, text, width): (usize, &str, usize),
) -> Outline {
    Outline {
        occurs: word.map_or_else(Vec::new, |word| occurs(text, word, width)),
        guides: Vec::new(),
        fold: blocks::opens(blocks, folded, at).map(|(shut, hides)| (shut, hides, at)),
    }
}

/// What the servers found on line `at` of `path`, in the columns the row draws.
fn faulted(
    app: &AppState,
    path: &str,
    (at, text, width): (usize, &str, usize),
) -> Vec<super::super::faults::Fault> {
    super::super::faults::on(super::super::faults::of(app, path, at), at, text, width)
}

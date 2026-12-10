//! The surface's lines wrapped to its width, and a folded block's lines taking no row.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use groove_controllers::AppState;
use groove_controllers::workspace_service::display_of;

use super::row::{Drawn, edited, text_of};
use crate::Ui;
use crate::views::session::Face;
use groove_types::DiffView;

/// The first row of each line, then the row past the last.
pub(crate) type Starts = Rc<Vec<usize>>;

/// What the starts were built for: the text's stamps, its lines, the width, the file, the folds.
type Key = (
    (u64, u64),
    usize,
    usize,
    String,
    Rc<Vec<super::blocks::Block>>,
);

/// The width a line is taken to have while lines do not wrap: wide enough for any.
pub(crate) const UNWRAPPED: usize = 1 << 30;

/// The lines' starts last built, what they were built for, and the width the last frame gave.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Wrapping {
    kept: RefCell<Option<(Key, Starts)>>,
    cols: Cell<usize>,
}

impl Wrapping {
    /// The characters a row of code holds, as the frame measured it.
    pub(crate) fn measured(&self, cols: usize) {
        self.cols.set(cols);
    }

    pub(crate) fn cols(&self) -> usize {
        self.cols.get()
    }
}

/// The surface's rows, while its lines wrap or a block is folded; `UNWRAPPED` when they do not wrap.
pub(crate) fn wrap_of(app: &AppState, ui: &Ui) -> Option<(Starts, usize)> {
    match ui.session.face() {
        Face::File => filed(app, ui),
        Face::Stream(view) => streamed(app, ui, view),
    }
}

/// The change's rows wrapped: always for a cluster write under review, else as the setting says.
fn streamed(app: &AppState, ui: &Ui, view: DiffView) -> Option<(Starts, usize)> {
    let cols = ui.session.kept.wrapping.cols();
    let wraps = app.config.wrap_code() || app.workspace.reviewed().is_some();
    let path = app.workspace.changes.focused()?;
    if !wraps || cols == 0 {
        return None;
    }
    let revision = super::row::open(app).map_or(0, |open| open.new.revision());
    let rows = app.workspace.changes.rows();
    let key = (
        (app.workspace.stamp, revision),
        rows,
        cols,
        format!("{view:?} {path}"),
        Rc::default(),
    );
    let starts = kept(ui, key, || {
        let tall = super::row::tall(app, view, cols);
        let mut starts = Vec::with_capacity(rows + 1);
        let mut row = 0;
        for one in tall {
            starts.push(row);
            row += one;
        }
        starts.push(row);
        starts
    });
    Some((starts, cols))
}

/// The starts kept for `key`, built again by `build` once it changed.
fn kept(ui: &Ui, key: Key, build: impl FnOnce() -> Vec<usize>) -> Starts {
    let mut kept = ui.session.kept.wrapping.kept.borrow_mut();
    if let Some((at, starts)) = kept.as_ref()
        && *at == key
    {
        return starts.clone();
    }
    let starts = Rc::new(build());
    *kept = Some((key, starts.clone()));
    starts
}

/// The file view's rows, while its lines wrap or a block is folded.
fn filed(app: &AppState, ui: &Ui) -> Option<(Starts, usize)> {
    let measured = ui.session.kept.wrapping.cols();
    let wraps = app.config.wrap_code() && measured > 0;
    let folded = super::blocks::folded(app, ui);
    if !wraps && folded.is_empty() {
        return None;
    }
    let cols = if wraps { measured } else { UNWRAPPED };
    let editor = edited(app, ui)?;
    let buffer = editor.buffer;
    let key = (
        (buffer.revision(), 0),
        buffer.lines(),
        cols,
        editor.path.to_string(),
        folded.clone(),
    );
    let starts = kept(ui, key, || {
        let width = buffer.document().indent().width();
        let lines = buffer.lines().max(1);
        let hidden = super::blocks::hidden(&folded, lines);
        let mut starts = Vec::with_capacity(lines + 1);
        let mut row = 0;
        for (line, hidden) in hidden.into_iter().enumerate() {
            starts.push(row);
            row += match (hidden, wraps) {
                (true, _) => 0,
                (false, false) => 1,
                (false, true) => {
                    let text = text_of(buffer, line);
                    parts(&text, width, cols)
                }
            };
        }
        starts.push(row);
        starts
    });
    Some((starts, cols))
}

/// How many rows `text` takes at `cols` characters a row.
pub(super) fn parts(text: &str, width: usize, cols: usize) -> usize {
    display_of(text, text.chars().count(), width)
        .div_ceil(cols.max(1))
        .max(1)
}

/// The rows in `window`, each the piece of its line's whole row that it shows.
pub(super) fn pieced(
    window: std::ops::Range<usize>,
    (starts, cols): (&[usize], usize),
    whole: impl FnOnce(std::ops::Range<usize>) -> Vec<Drawn>,
) -> Vec<Drawn> {
    let first = line_of(starts, window.start).0;
    let last = line_of(starts, window.end.saturating_sub(1)).0;
    let rows = whole(first..last + 1);
    window
        .filter_map(|row| {
            let (line, part) = line_of(starts, row);
            Some(piece(rows.get(line - first)?, part, cols))
        })
        .collect()
}

/// The first row a line of the view stands on: itself while nothing wraps.
pub(crate) fn first_row(app: &AppState, ui: &Ui, line: usize) -> usize {
    match wrap_of(app, ui) {
        Some((starts, _)) => starts.get(line).copied().unwrap_or(line),
        None => line,
    }
}

/// The line a row shows, and which of the line's rows it is.
pub(crate) fn line_of(starts: &[usize], row: usize) -> (usize, usize) {
    let line = starts
        .partition_point(|start| *start <= row)
        .saturating_sub(1);
    (line, row - starts[line])
}

/// One of a line's rows: its columns from `part * cols`, the numbers on its first row only.
pub(super) fn piece(whole: &Drawn, part: usize, cols: usize) -> Drawn {
    let (from, to) = (part * cols, (part + 1) * cols);
    let chars = whole.text.chars().count();
    let tail = to >= chars;
    let byte = |col: usize| {
        whole
            .text
            .char_indices()
            .nth(col)
            .map_or(whole.text.len(), |(at, _)| at)
    };
    let (start, end) = (byte(from.min(chars)), byte(to.min(chars)));
    let spans = groove_types::spans_within(&whole.spans, start..end);
    let clip = |(a, b): (usize, usize)| {
        let (a, b) = (a.max(from), b.min(to));
        (a < b).then(|| (a - from, b - from))
    };
    Drawn {
        text: whole.text[start..end].to_string(),
        spans,
        gutters: match part {
            0 => whole.gutters.clone(),
            _ => vec![String::new(); whole.gutters.len()],
        },
        kind: whole.kind,
        caret: whole
            .caret
            .filter(|at| *at >= from && (*at < to || tail))
            .map(|at| at - from),
        held: whole.held.and_then(|(a, b, through)| {
            let (a, b) = (a.max(from), b.min(to));
            (a < b || (a == b && tail && through)).then(|| (a - from, b - from, through && tail))
        }),
        mark: whole.mark,
        empty: whole.empty,
        found: whole.found.iter().copied().filter_map(clip).collect(),
        words: whole.words.iter().copied().filter_map(clip).collect(),
        standing: whole.standing.and_then(clip),
        faults: within(&whole.faults, (from, to)),
        outline: outlined(&whole.outline, part, clip),
    }
}

/// A piece's share of its line's outline: the occurrences it covers, the guides and fold on its first.
fn outlined(
    whole: &super::row::Outline,
    part: usize,
    clip: impl Fn((usize, usize)) -> Option<(usize, usize)>,
) -> super::row::Outline {
    super::row::Outline {
        occurs: whole.occurs.iter().copied().filter_map(clip).collect(),
        guides: match part {
            0 => whole.guides.clone(),
            _ => Vec::new(),
        },
        fold: whole.fold.filter(|_| part == 0),
    }
}

/// The faults over columns `from` to `to`, counted from `from`.
fn within(
    faults: &[super::faults::Fault],
    (from, to): (usize, usize),
) -> Vec<super::faults::Fault> {
    faults
        .iter()
        .filter_map(|(a, b, severity)| {
            let (a, b) = ((*a).max(from), (*b).min(to));
            (a < b).then(|| (a - from, b - from, *severity))
        })
        .collect()
}

/// The row the caret stands on, among the wrapped rows of the file view.
pub(crate) fn row_of(starts: &[usize], cols: usize, (line, display): (usize, usize)) -> usize {
    let (first, next) = (
        starts.get(line).copied().unwrap_or(0),
        starts.get(line + 1).copied(),
    );
    let parts = next.map_or(1, |next| next - first);
    first + (display / cols.max(1)).min(parts.saturating_sub(1))
}

/// The line and display column one wrapped row up or down.
pub(crate) fn stepped(
    starts: &[usize],
    cols: usize,
    (line, display): (usize, usize),
    down: bool,
) -> Option<(usize, usize)> {
    let row = row_of(starts, cols, (line, display));
    let next = match down {
        true => row + 1,
        false => row.checked_sub(1)?,
    };
    if next >= starts.last().copied().unwrap_or(0) {
        return None;
    }
    let (line, part) = line_of(starts, next);
    Some((line, part * cols + display % cols.max(1)))
}

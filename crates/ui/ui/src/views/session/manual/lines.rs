//! The terminal as blocks of the grid: its output, Groove's row over its prompt, the prompt.

use std::ops::Range;

use groove_controllers::AppState;
use groove_controllers::shell_service::{Shape, Shell};
use groove_types::ScreenCell;
use groove_ui_kit::base::style::Role;

use super::told::told;
use crate::grid::{Blocks, Field, Item, Pen, Row, Span, key_of};

pub(super) const OUTPUT: u64 = 0x4f55_5450;
const TOLD: u64 = 0x544f_4c44;
pub(super) const PROMPT: u64 = 0x5052_4f4d;
const SAID: u64 = 0x5341_4944;
const EXITED: u64 = 0x4558_4954;

/// One block of the terminal's grid.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Part {
    /// The terminal's rows, counted from its oldest line kept.
    Rows(u64, Range<usize>),
    Told,
    Said(String),
    Exited(u32),
}

/// The terminal's blocks, read from its shape this frame.
pub(crate) struct Lines<'a> {
    pub app: &'a AppState,
    pub shell: &'a Shell,
    pub parts: Vec<Part>,
    pub shape: Option<Shape>,
    pub revision: u64,
}

impl<'a> Lines<'a> {
    /// `shell`'s blocks; its prompt cut while the agent's line stands for it.
    pub(crate) fn of(app: &'a AppState, shell: &'a Shell, agent: bool) -> Self {
        let shape = shell.terminal.as_ref().map(|one| one.shape());
        let mut parts = match (&shape, &shell.failed) {
            (Some(shape), _) => rows(shape, agent),
            (None, Some(why)) => vec![Part::Said(why.clone())],
            (None, None) => vec![Part::Said("starting the shell…".into())],
        };
        parts.extend(shell.exited.map(Part::Exited));
        let terminal = shape.as_ref().map(|one| one.revision);
        let read = (app.shell.revision(), terminal, app.config.stamp());
        Self {
            app,
            shell,
            parts,
            shape,
            revision: key_of((read, agent)),
        }
    }

    /// The prompt's first row while it stands under Groove's own row.
    pub(crate) fn banded(&self) -> Option<usize> {
        self.parts.iter().find_map(|one| match one {
            Part::Rows(PROMPT, rows) => Some(rows.start),
            _ => None,
        })
    }
}

/// The output, and the prompt under Groove's row while the shell waits on a line.
fn rows(shape: &Shape, agent: bool) -> Vec<Part> {
    let mut end = shape.len();
    let prompt = shape.prompt.filter(|from| *from < end && !shape.alternate);
    match (prompt, agent) {
        (Some(from), true) => end = from,
        (Some(from), false) => {
            return vec![
                Part::Rows(OUTPUT, 0..from),
                Part::Told,
                Part::Rows(PROMPT, from..end),
            ];
        }
        _ => {}
    }
    vec![Part::Rows(OUTPUT, 0..end)]
}

/// The row a terminal prints as `cells`: a span each run of one pen.
pub(crate) fn row_of(cells: &[ScreenCell]) -> Row<'static> {
    let mut spans = Vec::new();
    let (mut text, mut pen) = (String::new(), None);
    for cell in cells.iter().filter(|one| !one.spacer) {
        let now = Pen {
            fg: cell.fg,
            bg: cell.bg,
            bold: cell.bold,
        };
        if let Some(was) = pen.filter(|one| *one != now) {
            spans.push(Span::pen(std::mem::take(&mut text), was));
        }
        pen = Some(now);
        text.push(cell.ch);
    }
    spans.extend(pen.map(|one| Span::pen(text, one)));
    Row::of(spans)
}

impl Blocks for Lines<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.parts.len()
    }

    fn key(&self, at: usize) -> u64 {
        match &self.parts[at] {
            Part::Rows(key, _) => *key,
            Part::Told => TOLD,
            Part::Said(_) => SAID,
            Part::Exited(_) => EXITED,
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn size(&self, at: usize) -> Option<usize> {
        match &self.parts[at] {
            Part::Rows(_, rows) => Some(rows.len()),
            _ => Some(1),
        }
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        match &self.parts[at] {
            Part::Rows(..) => Vec::new(),
            Part::Told => vec![told(self.shell, self.app)],
            Part::Said(why) => vec![Field::state(why.as_str(), Role::Faint).row()],
            Part::Exited(code) => {
                let said = format!("exited {code}");
                vec![Field::state(said, Role::Faint).row()]
            }
        }
    }

    fn items(&self, at: usize) -> Option<usize> {
        self.size(at)
    }

    fn item(&self, at: usize, n: usize) -> Item {
        let (Part::Rows(_, rows), Some(shape)) = (&self.parts[at], &self.shape) else {
            return Item::new(n as u64, self.revision);
        };
        let row = rows.start + n;
        let stamp = match row < shape.above {
            true => key_of((shape.kept, self.app.config.stamp())),
            false => shape.revision,
        };
        Item::new(shape.shed + row as u64, stamp)
    }

    fn item_rows(&self, at: usize, n: usize) -> Vec<Row<'_>> {
        let Part::Rows(_, rows) = &self.parts[at] else {
            return self.lines(at);
        };
        let row = rows.start + n;
        let terminal = self.shell.terminal.as_ref();
        let line = terminal.and_then(|one| one.lines(row..row + 1).pop());
        vec![line.map_or_else(Row::blank, |one| row_of(&one))]
    }

    fn keeps_starts(&self, at: usize) -> bool {
        matches!(self.parts[at], Part::Rows(..))
    }

    fn item_at(&self, _at: usize, row: usize) -> Option<(usize, usize)> {
        Some((row, 0))
    }

    fn item_start(&self, _at: usize, n: usize) -> Option<usize> {
        Some(n)
    }

    fn item_of(&self, at: usize, id: u64) -> Option<usize> {
        let (Part::Rows(_, rows), Some(shape)) = (&self.parts[at], &self.shape) else {
            return None;
        };
        let row = usize::try_from(id.checked_sub(shape.shed)?).ok()?;
        rows.contains(&row).then(|| row - rows.start)
    }
}

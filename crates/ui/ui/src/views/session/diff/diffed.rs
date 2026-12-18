//! The diff's text on rows of the grid: the focused file one block, each of its rows an item.

use groove_controllers::AppState;
use groove_controllers::workspace::Slot;
use groove_controllers::workspace_service::{Aligned, Document, shown};
use groove_types::{Capture, DiffView, Row as Paired, RowKind};
use groove_ui_kit::base::style::Role;

use super::row::{Side, blank, kind, open, source};
use super::shown::Shown;
use super::wrapping::{Starts, UNWRAPPED, line_of};
use crate::components::cells::{rows_of, width};
use crate::grid::{Blocks, Ink, Item, Row, Span, key_of};
use crate::views::session::stream::led;

/// One side of the focused file's rows, each laid once while its line's id holds.
pub(super) struct DiffRows<'a> {
    app: &'a AppState,
    slot: Slot,
    file: &'a Aligned,
    shown: &'a Shown,
    view: DiffView,
    side: Side,
    wrap: Option<(Starts, usize)>,
    /// The cells across a whole row, which a gap's words are centred in.
    wide: usize,
}

impl<'a> DiffRows<'a> {
    pub(super) fn new(
        (app, slot): (&'a AppState, Slot),
        shown: &'a Shown,
        (view, side): (DiffView, Side),
        (wrap, wide): (Option<(Starts, usize)>, usize),
    ) -> Option<Self> {
        let changes = &app.workspace.diff(slot).changes;
        let file = changes.get(changes.focused()?)?;
        Some(Self {
            app,
            slot,
            file,
            shown,
            view,
            side,
            wrap,
            wide,
        })
    }

    fn rows(&self) -> usize {
        self.app.workspace.diff(self.slot).changes.rows()
    }

    fn cols(&self) -> usize {
        self.wrap.as_ref().map_or(UNWRAPPED, |(_, cols)| *cols)
    }

    fn sides(&self) -> Option<(&Document, &Document)> {
        self.app.workspace.sides(self.slot, &self.file.path)
    }

    /// The side row `at` reads, its line there, and whether it changed; none for a gap or a blank.
    fn line_of(&self, at: usize) -> Option<(Side, Option<u32>, bool)> {
        let row = self.file.row(at)?;
        let side = source(&row, self.view, self.side);
        if matches!(row.kind, RowKind::Gap(_)) || blank(&row, self.view, side) {
            return None;
        }
        let line = match side {
            Side::Old => row.old,
            Side::New => row.new,
        };
        let changed = !matches!(kind(&row, self.view, side), RowKind::Context);
        Some((side, line, changed))
    }

    fn doc(&self, side: Side) -> Option<&Document> {
        let (old, new) = self.sides()?;
        Some(match side {
            Side::Old => old,
            Side::New => new,
        })
    }

    fn stamped(&self, at: usize) -> Item {
        let Some(row) = self.file.row(at) else {
            return Item::new(key_of(("none", at)), 0);
        };
        let Some((side, line, changed)) = self.line_of(at) else {
            let lines = match row.kind {
                RowKind::Gap(lines) => Some(lines),
                _ => None,
            };
            return Item::new(empty_id(&row, at), key_of((lines, self.item_size(0, at))));
        };
        let id = key_of((side == Side::Old, line));
        let read = line.and_then(|one| {
            let doc = self.doc(side)?;
            Some((doc.line_id(one as usize)?, doc.line_stamp(one as usize)?))
        });
        let stamp = read.map_or_else(|| key_of(self.app.workspace.stamp), key_of);
        Item::new(id, key_of((stamp, changed, self.item_size(0, at))))
    }

    /// Row `at`'s text: its line kept under its id, or the change's own text; a gap's words centred.
    fn laid(&self, at: usize) -> Vec<Row<'static>> {
        let Some(row) = self.file.row(at) else {
            return Vec::new();
        };
        if let RowKind::Gap(_) = row.kind {
            return vec![self.banner(&self.file.text(at))];
        }
        let Some((side, line, changed)) = self.line_of(at) else {
            return Vec::new();
        };
        let kept = match (self.doc(side), line) {
            (Some(doc), Some(line)) => self.shown.rows(doc, line as usize, self.cols()),
            _ => self.plain(&self.file.text(at)),
        };
        match changed {
            true => kept.into_iter().map(quieted).collect(),
            false => kept,
        }
    }

    fn banner(&self, said: &str) -> Row<'static> {
        let mut row = Row::blank();
        let lead = self.wide.saturating_sub(width(said)) / 2;
        row.push(Span::thin(" ".repeat(lead), Role::Text));
        row.push(Span::thin(said.to_string(), Role::Ghost));
        row
    }

    fn plain(&self, text: &str) -> Vec<Row<'static>> {
        let (text, _) = shown(text, &[], self.file.indent);
        let rows = rows_of(&text, self.cols());
        rows.map(|(range, lead)| led(lead, &text[range], &[]))
            .collect()
    }
}

/// What names a row with no line on this side: the lines it stands beside.
fn empty_id(row: &Paired, at: usize) -> u64 {
    key_of((
        "empty",
        row.old,
        row.new,
        matches!(row.kind, RowKind::Gap(_)).then_some(at),
    ))
}

/// A changed row's comments in the quieter colour its ground asks for.
fn quieted(mut row: Row<'static>) -> Row<'static> {
    for span in &mut row.spans {
        if span.ink == Ink::Capture(Capture::Comment) {
            span.ink = Ink::Role(Role::Muted);
        }
    }
    row
}

impl Blocks for DiffRows<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        1
    }

    fn key(&self, _at: usize) -> u64 {
        key_of((&self.file.path, self.side == Side::Old))
    }

    fn revision(&self) -> u64 {
        let edited = open(self.app).map(|one| (one.new.revision(), one.new.painted()));
        let rows = self
            .wrap
            .as_ref()
            .map(|(starts, _)| std::rc::Rc::as_ptr(starts) as usize);
        let sides = self.sides().is_some();
        let at = (self.app.workspace.stamp, edited, sides);
        key_of((self.key(0), at, self.rows(), rows, (self.cols(), self.wide)))
    }

    fn size(&self, _at: usize) -> Option<usize> {
        Some(match &self.wrap {
            Some((starts, _)) => starts.last().copied().unwrap_or_default(),
            None => self.rows(),
        })
    }

    fn heads(&self, _at: usize) -> bool {
        false
    }

    fn items(&self, _at: usize) -> Option<usize> {
        Some(self.rows())
    }

    fn item(&self, _at: usize, n: usize) -> Item {
        self.stamped(n)
    }

    fn item_rows(&self, _at: usize, n: usize) -> Vec<Row<'_>> {
        #[cfg(test)]
        if !crate::grid::sound::checking() {
            LAID.with(|one| one.set(one.get() + 1));
        }
        let size = self.item_size(0, n).unwrap_or(1);
        let mut rows = self.laid(n);
        rows.resize_with(size, Row::blank);
        rows
    }

    fn item_size(&self, _at: usize, n: usize) -> Option<usize> {
        let Some((starts, _)) = &self.wrap else {
            return Some(1);
        };
        Some(starts.get(n + 1)? - starts.get(n)?)
    }

    fn keeps_starts(&self, _at: usize) -> bool {
        true
    }

    fn item_at(&self, _at: usize, row: usize) -> Option<(usize, usize)> {
        Some(match &self.wrap {
            Some((starts, _)) => line_of(starts, row),
            None => (row, 0),
        })
    }

    fn item_start(&self, _at: usize, n: usize) -> Option<usize> {
        match &self.wrap {
            Some((starts, _)) => starts.get(n).copied(),
            None => (n < self.rows()).then_some(n),
        }
    }
}

#[cfg(test)]
thread_local! {
    static LAID: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many of the diff's rows were laid on this thread so far.
#[cfg(test)]
pub(crate) fn laid_items() -> usize {
    LAID.with(std::cell::Cell::get)
}

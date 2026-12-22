//! `/` on a pane of the grid: the query typed at its foot, its hits marked, counted and stepped through.

use std::any::TypeId;
use std::ops::Range;

use groove_controllers::{AppState, Command};
use groove_types::Timestamp;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::grid::search::{self, Hit};

use super::overlay::Marks;
use super::{Blocks, Grid, Ground, Pane, Place, Row, RowKey, Sight, Span, kept, scrolled};
use crate::Ui;
use crate::components::Input;
use crate::ctx::Ctx;
use groove_gfx::Rect;
use groove_ui_kit::grid::paint::paint;
use groove_ui_kit::layout::{Spec, column_in};

/// A search on one pane: what is typed, the hit it stands on, where the pane stood before it.
#[derive(Debug, Clone, PartialEq)]
pub struct Slash {
    pub query: Input,
    pub typing: bool,
    pub pane: TypeId,
    pub at: Option<(RowKey, (usize, usize))>,
    pub back: Place,
    /// The hit it stands on, counted from one, and the hits counted, once counted.
    pub count: Option<(usize, usize)>,
    pub found: Found,
}

/// Every hit of `query` in the grid, kept while the grid reads the same at the same width.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Found {
    query: String,
    read: (u64, usize, usize),
    pub all: Vec<(usize, Hit)>,
}

impl Slash {
    pub(crate) fn of<P: Pane>(ui: &Ui) -> Option<&Slash> {
        ui.slash
            .as_ref()
            .filter(|one| one.pane == TypeId::of::<P>())
    }
}

/// `/` opened on pane `P`, from where it stands.
pub(crate) fn opened<P: Pane>(ui: &mut Ui) {
    ui.slash = Some(Slash {
        query: Input::default(),
        typing: true,
        pane: TypeId::of::<P>(),
        at: None,
        back: P::place(ui).clone(),
        count: None,
        found: Found::default(),
    });
}

/// Each hit in `rows` of the grid laid `cols` wide, by its row.
pub(crate) fn hits<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    rows: Range<usize>,
    query: &str,
    (cols, now): (usize, Timestamp),
) -> Vec<(usize, Hit)> {
    let rows = grid.rows(rows.start.min(grid.len())..rows.end.min(grid.len()));
    let mut seeker = search::Seeker::new(query);
    let mut found = Vec::new();
    for (at, row) in rows {
        let hits = seeker.hits(row, (cols, now));
        found.extend(hits.into_iter().map(|hit| (at, hit)));
    }
    found
}

/// Every hit of `query`, read again only when the grid changed.
pub(crate) fn every<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    last: &Found,
    query: &str,
    laid: (usize, Timestamp),
) -> Found {
    let read = (grid.blocks.revision(), grid.len(), laid.0);
    if read == last.read && query == last.query {
        return last.clone();
    }
    Found {
        query: query.to_string(),
        read,
        all: hits(grid, 0..grid.len(), query, laid),
    }
}

/// The first hit from row `origin` on, around the end.
pub(crate) fn first<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    origin: usize,
    query: &str,
    laid: (usize, Timestamp),
) -> Option<(usize, Hit)> {
    let mut seeker = search::Seeker::new(query);
    let origin = origin.min(grid.len());
    for rows in [origin..grid.len(), 0..origin] {
        for (at, row) in grid.rows(rows) {
            if let Some(hit) = seeker.hits(row, laid).into_iter().next() {
                return Some((at, hit));
            }
        }
    }
    None
}

/// What pane `P`'s search marks over the rows in `seen`.
pub(crate) fn marked<P: Pane>(
    ui: &Ui,
    (grid, seen): (&Grid<P::Blocks<'_>>, Range<usize>),
    laid: (usize, Timestamp),
    marks: &mut Marks,
) {
    let Some(slash) = Slash::of::<P>(ui) else {
        return;
    };
    for (at, hit) in hits(grid, seen, slash.query.text(), laid) {
        if let Some(key) = grid.key_at(at) {
            let standing = slash.at == Some((key, hit.cols));
            marks.found.push((key, hit.cols, standing));
        }
    }
}

/// The query row at a pane's foot: what is typed, its caret while typed, and what it says at its end.
pub(crate) fn foot(query: &Input, typing: bool, said: Option<(String, Role)>) -> Row<'static> {
    let mut row = Row::of(vec![
        Span::thin("/", Role::Accent),
        Span::thin(query.text().to_string(), Role::Text),
    ]);
    if typing {
        let (caret, selected) = query.typing().cells();
        row.caret = Some(1 + caret);
        row.block = query.normal();
        row.selected = selected.map(|(from, to)| (1 + from, 1 + to));
    }
    row.end = said
        .into_iter()
        .map(|(text, role)| Span::thin(text, role))
        .collect();
    row.ground = Ground::Well;
    row
}

impl Slash {
    /// `none` while nothing is found, else the hit it stands on of those counted, once counted.
    fn said(&self) -> Option<(String, Role)> {
        match (self.query.is_empty(), self.at, self.count) {
            (true, ..) => None,
            (false, None, _) => Some(("none".into(), Role::Bad)),
            (false, Some(_), Some((at, all))) => Some((format!("{at}/{all}"), Role::Faint)),
            (false, Some(_), None) => None,
        }
    }
}

/// `area` less its foot line while pane `P` holds a search, and that line.
pub(crate) fn footed<P: Pane>(ctx: &Ctx, ui: &Ui, area: Rect) -> (Rect, Option<Rect>) {
    if Slash::of::<P>(ui).is_none() {
        return (area, None);
    }
    let tall = Spec::default().height(ctx.cell.height);
    let [area, foot] = column_in(area, [Spec::fill(), tall]);
    (area, Some(foot))
}

/// Pane `P`'s query row on `line`.
pub(crate) fn typed_at<P: Pane>(ctx: &mut Ctx, ui: &Ui, line: Rect) {
    if let Some(slash) = Slash::of::<P>(ui) {
        paint(ctx, line, &foot(&slash.query, slash.typing, slash.said()));
    }
}

/// Where a jump lands: the hit it stands on, the row held, the scroll kept, the hit counted.
pub(crate) struct Jump {
    at: Option<(RowKey, (usize, usize))>,
    head: Option<RowKey>,
    scroll: f32,
    counted: Option<(usize, Found)>,
}

/// The jump to `hit` on row `to`, the `nth` of those `counted` when they are: row `to` scrolled into sight.
pub(crate) fn jump<P: Pane>(
    ui: &Ui,
    (grid, sight): (&Grid<P::Blocks<'_>>, Sight),
    (to, hit): (usize, Hit),
    counted: Option<(usize, Found)>,
) -> Jump {
    let scroll = scrolled::<P>(sight, P::place(ui).scroll);
    Jump {
        at: grid.key_at(to).map(|key| (key, hit.cols)),
        head: grid.key_at(grid.chain_head(to)),
        scroll: kept::<P>(sight, sight.showing(to, scroll)),
        counted,
    }
}

impl Jump {
    /// Pane `P` scrolled and holding the hit's row, the search standing on it.
    pub(crate) fn landed<P: Pane>(self, ui: &mut Ui, app: &AppState) -> Vec<Command> {
        let place = P::place_mut(ui);
        place.scroll = self.scroll;
        if let Some((key, (from, to))) = self.at.filter(|(key, _)| Some(*key) == self.head) {
            (place.col, place.anchor) = (to.saturating_sub(1), Some((key, from)));
        }
        if let Some(slash) = ui.slash.as_mut() {
            slash.at = self.at;
            slash.count = None;
            if let Some((nth, found)) = self.counted {
                slash.count = Some((nth + 1, found.all.len()));
                slash.found = found;
            }
        }
        P::hold(ui, app, self.head)
    }
}

/// The hit after `from`, or before it, around the ends, `from` itself when `on`; and its place.
pub(crate) fn next(
    all: &[(usize, Hit)],
    (from, on): ((usize, usize), bool),
    forward: bool,
) -> Option<((usize, Hit), usize)> {
    let place = |(at, hit): &(usize, Hit)| (*at, hit.cols.0);
    let after = |one: &(usize, Hit)| place(one) > from || (on && place(one) == from);
    let before = |one: &(usize, Hit)| place(one) < from || (on && place(one) == from);
    let found = match forward {
        true => all.iter().position(after).unwrap_or(0),
        false => all
            .iter()
            .rposition(before)
            .unwrap_or(all.len().checked_sub(1)?),
    };
    Some((*all.get(found)?, found))
}

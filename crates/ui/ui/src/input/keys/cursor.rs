//! NORMAL's block cursor on a pane of the grid: its motions, `;`, `y`, and enter on its cell.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::grid::cursor::{self, Moved};
use crate::grid::{Blocks, Grid, Pane, RowKey, kept, scrolled, walked};
use crate::hit::{Hits, Target};
use crate::keymap::{Normal, Part};
use groove_ui_kit::grid::motion;
use groove_ui_kit::grid::search::cells_of;

/// What the key does with the cursor, read before the grid lets go of the state.
enum Done {
    Go(Option<RowKey>, usize, Option<(RowKey, usize)>, f32),
    Copy(String),
    Press(Target, RowKey, usize),
    /// The selection set whatever the mode: its row, cell, anchor and whether it holds rows.
    Pick(Option<RowKey>, usize, Option<(RowKey, usize)>, bool, f32),
}

/// What a NORMAL key does with pane `P`'s cursor; `None` when it is not the cursor's.
pub(super) fn keyed<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    P::CURSOR?;
    let visual = ui.key_mode(app).visual();
    Some(match done::<P>(act, ui, app, seen)? {
        Done::Go(held, col, anchor, scroll) => {
            let place = P::place_mut(ui);
            match visual {
                Some(_) if act == Normal::Collapse => place.anchor = held.map(|one| (one, col)),
                Some(_) => {}
                None => (place.anchor, place.rows) = (anchor, false),
            }
            (place.col, place.scroll) = (col, scroll);
            P::hold(ui, app, held)
        }
        Done::Pick(held, col, anchor, rows, scroll) => {
            let place = P::place_mut(ui);
            (place.col, place.anchor, place.rows, place.scroll) = (col, anchor, rows, scroll);
            P::hold(ui, app, held)
        }
        Done::Copy(text) => {
            if visual.is_some() {
                ui.switch_mode(app, crate::KeyMode::Normal);
            }
            vec![Command::Workspace(workspace::Command::CopyText { text })]
        }
        Done::Press(target, key, col) => {
            let mut sent = super::super::pointer::pressed(target, ui, app, seen);
            P::place_mut(ui).col = col;
            sent.extend(P::hold(ui, app, Some(key)));
            sent
        }
    })
}

fn done<P: Pane>(act: Normal, ui: &Ui, app: &AppState, seen: (&Hits, Metrics)) -> Option<Done> {
    let laid = P::laid(seen.0);
    let grid = P::grid(app, ui, laid.cols)?;
    let sight = super::grid::sight_of::<P>(&grid, laid, seen.1);
    let (place, told) = (P::place(ui), (laid.cols, seen.1.now));
    let scroll = scrolled::<P>(sight, place.scroll);
    let now = P::held(app, ui).and_then(|one| grid.find(one));
    let at = match now {
        Some(at) => at,
        None => walked(Normal::Down, sight, Vec::new, (None, scroll))?.0,
    };
    let (key, row) = (grid.key_at(at)?, grid.line(at)?.0);
    let go = |to: usize, col: usize, anchor: Option<usize>| {
        let key = grid.key_at(to);
        let scroll = kept::<P>(sight, sight.showing(to, scroll));
        Done::Go(key, col, key.zip(anchor), scroll)
    };
    let col = motion::lead(&cells_of(row, told), place.col);
    let rows = ui.key_mode(app).visual().unwrap_or(place.rows);
    Some(match act {
        Normal::Collapse => go(at, col, None),
        Normal::Copy => Done::Copy(cursor::said(&grid, (at, place), told)),
        Normal::Visual(_) => {
            let anchor = place.anchor.or(Some((key, col)));
            Done::Pick(Some(key), col, anchor, rows, scroll)
        }
        Normal::Object(inner, piece) => {
            let one = crate::grid::picked::picked(&grid, (at, col), (inner, piece), told)?;
            let anchor = grid.key_at(one.anchor.0).map(|key| (key, one.anchor.1));
            let scroll = kept::<P>(sight, sight.showing(one.row, scroll));
            Done::Pick(grid.key_at(one.row), one.col, anchor, one.rows, scroll)
        }
        Normal::Field(on) if !P::COLUMNS => tab_pressed(&grid, (at, col), on)?,
        Normal::Sight(part) => {
            let to = in_sight(sight.seen(scroll), part)?;
            go(grid.stop(to, part != Part::Foot), place.col, None)
        }
        Normal::Scroll(part) => {
            let scroll = kept::<P>(sight, sight.placed(at, scroll, part.share()));
            Done::Go(Some(key), place.col, place.anchor, scroll)
        }
        _ => {
            let Moved { row, col, anchor } = cursor::moved(act, &grid, (at, place.col), told)?;
            go(row, col, anchor)
        }
    })
}

/// Tab or shift+Tab on the tab row over row `at`, which it then holds.
fn tab_pressed<B: Blocks<Target = Target>>(
    grid: &Grid<B>,
    (at, col): (usize, usize),
    on: bool,
) -> Option<Done> {
    let tab = tabbed(grid, at)?;
    let [back, next] = grid.line(tab)?.0.sides.clone()?;
    let col = if tab == at { col } else { 0 };
    Some(Done::Press(
        if on { next } else { back },
        grid.key_at(tab)?,
        col,
    ))
}

/// The tab row over row `at`: its own, its fold's head, else a pinned one.
fn tabbed<B: Blocks<Target = Target>>(grid: &Grid<B>, at: usize) -> Option<usize> {
    let tabs = |one: usize| grid.line(one).is_some_and(|(row, _)| row.sides.is_some());
    let fold = grid.line(at)?.0.fold.as_ref();
    let head = fold.and_then(|one| grid.head_of(at, &one.target));
    let pinned = (0..grid.pinned).find(|one| tabs(*one));
    [Some(at), head]
        .into_iter()
        .flatten()
        .find(|one| tabs(*one))
        .or(pinned)
}

/// The row at `part` of the rows in sight.
fn in_sight(seen: std::ops::Range<usize>, part: Part) -> Option<usize> {
    let last = seen.end.checked_sub(1)?.max(seen.start);
    Some(match part {
        Part::Top => seen.start,
        Part::Middle => (seen.start + last) / 2,
        Part::Foot => last,
    })
}

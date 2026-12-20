//! NORMAL's block cursor on a pane of the grid: its motions, `;`, `y`, and enter on its cell.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::grid::cursor::{self, Moved};
use crate::grid::{Pane, RowKey, kept, scrolled, walked};
use crate::hit::{Hits, Target};
use crate::keymap::{Normal, Part};

/// What the key does with the cursor, read before the grid lets go of the state.
enum Done {
    Go(Option<RowKey>, usize, Option<(RowKey, usize)>, f32),
    Copy(String),
    Press(Target, RowKey, usize),
}

/// What a NORMAL key does with pane `P`'s cursor; `None` when it is not the cursor's.
pub(super) fn keyed<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    P::CURSOR?;
    Some(match done::<P>(act, ui, app, seen)? {
        Done::Go(held, col, anchor, scroll) => {
            let place = P::place_mut(ui);
            (place.col, place.anchor, place.scroll) = (col, anchor, scroll);
            P::hold(ui, app, held)
        }
        Done::Copy(text) => vec![Command::Workspace(workspace::Command::CopyText { text })],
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
    let (col, cols) = cursor::chosen::<P>(row, key, place, told);
    Some(match act {
        Normal::Collapse => go(at, col, None),
        Normal::Copy => Done::Copy(cursor::said(row, cols, told)),
        Normal::Field(on) if !P::COLUMNS => {
            let [back, next] = row.sides.clone()?;
            Done::Press(if on { next } else { back }, key, col)
        }
        Normal::Sight(part) => {
            let seen = sight.seen(scroll);
            let last = seen.end.checked_sub(1)?.max(seen.start);
            let to = match part {
                Part::Top => seen.start,
                Part::Middle => (seen.start + last) / 2,
                Part::Foot => last,
            };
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

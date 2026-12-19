//! NORMAL on a pane of the grid: the held row walked, folded, entered, acted on or copied.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use super::super::Key;
use crate::Ui;
use crate::grid::{Blocks, Grid, Pane, Row, RowKey, Sight, kept, scrolled, walked};
use crate::hit::{Hits, Target};
use crate::keymap::Normal;

/// What the key does on the held row, read before the grid lets go of the state.
enum Then {
    Press(Target, Option<RowKey>),
    Copy(String),
    Walk(Option<RowKey>, f32),
    Menu(Option<Target>, (f32, f32)),
    Split(Option<Target>),
}

/// What a NORMAL key does on pane `P`; `None` when it is none of the pane's keys.
pub(crate) fn keyed<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if let Some(sent) = super::slash::acted::<P>(act, ui, app, seen) {
        return Some(sent);
    }
    Some(match then::<P>(act, ui, app, seen)? {
        Then::Copy(text) => vec![Command::Workspace(workspace::Command::CopyText { text })],
        Then::Press(target, head) => {
            let mut sent = super::super::pointer::pressed(target, ui, app, seen);
            if head.is_some() {
                sent.extend(P::hold(ui, app, head));
            }
            sent
        }
        Then::Walk(held, scroll) => {
            P::place_mut(ui).scroll = scroll;
            P::hold(ui, app, held)
        }
        Then::Menu(target, at) => {
            super::super::pointer::menu::opened_at(target, at, ui, app, seen);
            Vec::new()
        }
        Then::Split(target) => super::super::pointer::menu::split(target, ui).unwrap_or_default(),
    })
}

fn then<P: Pane>(act: Normal, ui: &Ui, app: &AppState, seen: (&Hits, Metrics)) -> Option<Then> {
    let laid = P::laid(seen.0);
    let grid = P::grid(app, ui, laid.cols)?;
    let sight = Sight {
        rows: grid.len(),
        line: seen.1.cell.height,
        room: laid.room.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    };
    let held_key = P::held(app, ui);
    let scroll = scrolled::<P>(sight, P::place(ui).scroll);
    let now = held_key.and_then(|one| grid.find(one));
    let held = now.and_then(|at| grid.line(at)).map(|(row, _)| row);
    Some(match act {
        Normal::Copy => Then::Copy(held?.text(seen.1.now)),
        Normal::Split => Then::Split(held?.target.clone()),
        Normal::Menu => {
            let last = now? + grid.chain(now?).max(1) - 1;
            let y = laid.room.y + sight.y(last, scroll) + sight.line;
            Then::Menu(held?.target.clone(), (laid.room.x, y))
        }
        Normal::Fold => folded(&grid, now?, held?.fold.clone()?.target),
        Normal::Open => {
            let held = held?;
            match (held.entered().cloned(), &held.fold) {
                (Some(target), _) => Then::Press(target, None),
                (None, Some(fold)) => folded(&grid, now?, fold.target.clone()),
                (None, None) => return None,
            }
        }
        Normal::Left | Normal::Right => {
            let [left, right] = held?.sides.clone()?;
            let side = if act == Normal::Left { left } else { right };
            Then::Press(side, held_key)
        }
        Normal::Act(key) => {
            let own = held.and_then(|row| found(&row.acts, key));
            Then::Press(own.or_else(|| found(&P::acts(app, ui), key))?, None)
        }
        _ => {
            let (to, scroll) = walked(act, sight, || grid.heads(), (now, scroll))?;
            let to = grid.stop(to, now.is_none_or(|at| to > at));
            let last = to + grid.chain(to).max(1) - 1;
            let scroll = sight.showing(to, sight.showing(last, scroll));
            let scroll = grid.clear(sight, (to, scroll));
            Then::Walk(grid.key_at(to), kept::<P>(sight, scroll))
        }
    })
}

/// The fold `target` pressed, its head held.
fn folded<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    at: usize,
    target: Target,
) -> Then {
    let head = grid.head_of(at, &target).and_then(|one| grid.key_at(one));
    Then::Press(target, head)
}

fn found(acts: &[(char, Target)], key: char) -> Option<Target> {
    acts.iter()
        .find(|(one, _)| *one == key)
        .map(|(_, target)| target.clone())
}

/// What enter presses on pane `P`'s held row.
pub(crate) fn held<P: Pane>(ui: &Ui, app: &AppState, hits: &Hits) -> Option<Target> {
    let grid = P::grid(app, ui, P::laid(hits).cols)?;
    let at = grid.find(P::held(app, ui)?)?;
    grid.line(at)?.0.entered().cloned()
}

/// Pane `P`'s held row.
pub(crate) fn held_row<P: Pane>(ui: &Ui, app: &AppState, hits: &Hits) -> Option<Row<'static>> {
    let grid = P::grid(app, ui, P::laid(hits).cols)?;
    let at = grid.find(P::held(app, ui)?)?;
    Some(grid.line(at)?.0.clone())
}

/// The act of a bare key on the rows of Settings, the board or the sidebar.
pub(crate) fn bare(key: Key) -> Option<Normal> {
    Some(match key {
        Key::Char('j') | Key::Down => Normal::Down,
        Key::Char('k') | Key::Up => Normal::Up,
        Key::Char('h') | Key::Left => Normal::Left,
        Key::Char('l') | Key::Right => Normal::Right,
        Key::Char('g') => Normal::Top,
        Key::Char('G') => Normal::Bottom,
        Key::Char('y') => Normal::Copy,
        Key::Char(':') => Normal::Menu,
        Key::Char('O') => Normal::Split,
        Key::Enter | Key::Char(' ') => Normal::Open,
        _ => return None,
    })
}

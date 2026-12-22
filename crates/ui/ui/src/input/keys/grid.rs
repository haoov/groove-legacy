//! NORMAL on a pane of the grid: the held row walked, folded, entered, acted on or copied.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use super::super::Key;
use crate::grid::{Blocks, Grid, Pane, RowKey, Sight, kept, scrolled, walked};
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::{Acted, Ui};

/// What the key does on the held row, read before the grid lets go of the state.
enum Then {
    Press(Target, Option<RowKey>),
    Copy(String),
    Walk(Option<RowKey>, f32),
    Menu((Option<Target>, Vec<Acted>), (f32, f32)),
    Split(Option<Target>, bool),
}

/// What a NORMAL key does on pane `P`, as many times as the count says; `None` when it is none of the pane's keys.
pub(crate) fn keyed<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let times = ui.count.take().filter(|_| repeats(act)).unwrap_or(1);
    let mut sent = once::<P>(act, ui, app, seen)?;
    for _ in 1..times {
        match once::<P>(act, ui, app, seen) {
            Some(more) => sent.extend(more),
            None => break,
        }
    }
    Some(sent)
}

/// Whether a count repeats `act`.
fn repeats(act: Normal) -> bool {
    matches!(
        act,
        Normal::Down
            | Normal::Up
            | Normal::Left
            | Normal::Right
            | Normal::Word(_)
            | Normal::Sought(..)
            | Normal::TurnBack
            | Normal::TurnOn
    )
}

fn once<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    if let Some(sent) = super::slash::acted::<P>(act, ui, app, seen) {
        return Some(sent);
    }
    if let Some(sent) = super::cursor::keyed::<P>(act, ui, app, seen) {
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
            let visual = ui.key_mode(app).visual().is_some();
            let place = P::place_mut(ui);
            place.scroll = scroll;
            if !visual {
                (place.anchor, place.rows) = (None, false);
            }
            P::hold(ui, app, held)
        }
        Then::Menu(held, at) => {
            super::super::pointer::menu::opened_at(held, at, ui, app, seen);
            Vec::new()
        }
        Then::Split(target, beside) => {
            super::super::pointer::menu::split(target, ui, beside).unwrap_or_default()
        }
    })
}

fn then<P: Pane>(act: Normal, ui: &Ui, app: &AppState, seen: (&Hits, Metrics)) -> Option<Then> {
    let laid = P::laid(seen.0);
    let grid = P::grid(app, ui, laid.cols)?;
    let sight = sight_of::<P>(&grid, laid, seen.1);
    let held_key = P::held(app, ui);
    let scroll = scrolled::<P>(sight, P::place(ui).scroll);
    let now = held_key.and_then(|one| grid.find(one));
    let held = now.and_then(|at| grid.line(at)).map(|(row, _)| row);
    Some(match act {
        Normal::Copy => Then::Copy(held?.text(seen.1.now)),
        Normal::Beside => Then::Split(held?.target.clone(), true),
        Normal::Below => Then::Split(held?.target.clone(), false),
        Normal::Menu => {
            let last = now? + grid.chain(now?).max(1) - 1;
            let at = (
                laid.room.x,
                laid.room.y + sight.y(last, scroll) + sight.line,
            );
            menu::<P>(held?, at, ui, app)
        }
        Normal::Fold | Normal::FoldOpen | Normal::FoldClose => fold(&grid, now?, held?, act)?,
        Normal::Out => out(&grid, sight, (now?, held?), scroll)?,
        Normal::Open => opened(&grid, now?, held?)?,
        Normal::Left | Normal::Right => {
            let [left, right] = held?.sides.clone()?;
            let side = if act == Normal::Left { left } else { right };
            Then::Press(side, held_key)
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

/// The column in sight of pane `P`'s grid, as it was last laid.
pub(super) fn sight_of<P: Pane>(
    grid: &Grid<P::Blocks<'_>>,
    laid: &crate::hit::chat::Laid,
    metrics: Metrics,
) -> Sight {
    Sight {
        rows: grid.len(),
        line: metrics.cell.height,
        room: laid.room.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    }
}

/// The held row's fold pressed: `zo` only while it is shut, `zc` only while it is open.
fn fold<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    at: usize,
    held: &crate::grid::Row,
    act: Normal,
) -> Option<Then> {
    let fold = held.fold.clone()?;
    let stays = (act == Normal::FoldOpen && fold.open) || (act == Normal::FoldClose && !fold.open);
    (!stays).then(|| folded(grid, at, fold.target))
}

/// Enter on the held row: what it enters, else its fold pressed.
fn opened<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    at: usize,
    held: &crate::grid::Row,
) -> Option<Then> {
    match (held.entered().cloned(), &held.fold) {
        (Some(target), _) => Some(Then::Press(target, None)),
        (None, Some(fold)) => Some(folded(grid, at, fold.target.clone())),
        (None, None) => None,
    }
}

/// `h` on a list: a row in a fold walks to its head, an open head shuts.
fn out<B: Blocks<Target = crate::hit::Target>>(
    grid: &Grid<B>,
    sight: Sight,
    (at, held): (usize, &crate::grid::Row),
    scroll: f32,
) -> Option<Then> {
    let fold = held.fold.clone()?;
    if fold.head {
        return fold.open.then(|| folded(grid, at, fold.target));
    }
    let head = grid.head_of(at, &fold.target)?;
    let scroll = sight.showing(head, scroll);
    Some(Then::Walk(grid.key_at(head), scroll))
}

/// The held row's menu, opened at `at` under it.
fn menu<P: Pane>(held: &crate::grid::Row, at: (f32, f32), ui: &Ui, app: &AppState) -> Then {
    Then::Menu((held.target.clone(), acts::<P>(held, ui, app)), at)
}

/// The held row's actions, then those of every row of pane `P`.
fn acts<P: Pane>(held: &crate::grid::Row, ui: &Ui, app: &AppState) -> Vec<Acted> {
    let all = held.acts.iter().cloned().chain(P::acts(app, ui));
    acted(ui.region(app), all)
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

/// The row's actions as its menu lists them, the first of each key, named by the key table.
fn acted(region: crate::Region, acts: impl Iterator<Item = (char, Target)>) -> Vec<Acted> {
    let mut out: Vec<Acted> = Vec::new();
    for (key, target) in acts {
        let label = crate::keymap::action(region, key).unwrap_or("act");
        if out.iter().all(|one| one.key != key) {
            out.push(Acted { key, label, target });
        }
    }
    out
}

/// What enter presses on pane `P`'s held row.
pub(crate) fn held<P: Pane>(ui: &Ui, app: &AppState, hits: &Hits) -> Option<Target> {
    let grid = P::grid(app, ui, P::laid(hits).cols)?;
    let at = grid.find(P::held(app, ui)?)?;
    grid.line(at)?.0.entered().cloned()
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
        Key::Char(',') => Normal::Menu,
        Key::Enter => Normal::Open,
        _ => return None,
    })
}

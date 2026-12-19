//! `/` on the pane that has the keys: the query typed, its hits counted on Enter, `n` and `N` stepped through.

use std::any::TypeId;

use groove_controllers::{AppState, Command};
use groove_ui_kit::base::ctx::Metrics;

use super::super::{Key, Modifiers};
use super::inputs::typing;
use crate::Ui;
use crate::grid::slash::{self, Jump};
use crate::grid::{Grid, Pane, Sight, Slash, scrolled};
use crate::hit::Hits;
use crate::keymap::{Keymap, Normal};
use crate::keymode::Region;
use crate::views::rail::{FeedPane, SessionsPane};
use crate::views::session::TerminalPane;
use crate::views::session::agent_pane::chat::ChatPane;
use crate::views::session::aside::AsidePane;
use crate::views::session::mr::ForgePane;
use crate::views::session::overview::moded::OverviewPane;
use crate::views::session::resources::{ListPane, ObjectPane};

/// `f::<P>(args)` on the grid pane `P` of `region`; `None` where the region has none.
macro_rules! paned {
    ($ui:expr, $region:expr, $f:ident($($arg:expr),*)) => {
        match $region {
            Region::Chat => Some($f::<ChatPane>($($arg),*)),
            Region::Forge => Some($f::<ForgePane>($($arg),*)),
            Region::Overview => Some($f::<OverviewPane>($($arg),*)),
            Region::Table => Some($f::<ListPane>($($arg),*)),
            Region::Object => Some($f::<ObjectPane>($($arg),*)),
            Region::Terminal => Some($f::<TerminalPane>($($arg),*)),
            Region::Rail if $ui.rail.feeding => Some($f::<FeedPane>($($arg),*)),
            Region::Rail => Some($f::<SessionsPane>($($arg),*)),
            Region::Sidebar => Some($f::<AsidePane>($($arg),*)),
            Region::Code | Region::Reading => None,
        }
    };
}

fn id<P: Pane>() -> TypeId {
    TypeId::of::<P>()
}

/// The search typed on the pane that has the keys.
pub(crate) fn typed<'a>(ui: &'a Ui, app: &AppState) -> Option<&'a Slash> {
    let pane = paned!(ui, ui.region(app), id())?;
    ui.slash
        .as_ref()
        .filter(|one| one.typing && one.pane == pane)
}

/// `/`, `n` and `N` on pane `P`; `None` for any other key.
pub(super) fn acted<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    match act {
        Normal::Search => slash::opened::<P>(ui),
        Normal::Next | Normal::Previous => {
            let stepped = stepped::<P>(act == Normal::Next, ui, app, seen);
            return Some(
                stepped
                    .map(|one| one.landed::<P>(ui, app))
                    .unwrap_or_default(),
            );
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// A key while the search is typed or its hits are marked: `None` hands it on.
pub(super) fn keyed(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, seen): (&Keymap, (&Hits, Metrics)),
) -> Option<Vec<Command>> {
    let pane = paned!(ui, ui.region(app), id())?;
    let slash = ui.slash.as_mut().filter(|one| one.pane == pane)?;
    match (key, slash.typing) {
        (Key::Escape, false) if !mods.ctrl && !mods.alt => ui.slash = None,
        (_, false) => return None,
        (Key::Escape, true) => return paned!(ui, ui.region(app), backed(ui, app)),
        (Key::Enter, true) => {
            slash.typing = false;
            return paned!(ui, ui.region(app), counted(ui, app, seen));
        }
        (_, true) => {
            let region = ui.region(app);
            return paned!(ui, region, typed_in((key, mods), ui, app, (keymap, seen)));
        }
    }
    Some(Vec::new())
}

/// The search closed, pane `P` back where it stood.
fn backed<P: Pane>(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(back) = ui.slash.take().map(|one| one.back) else {
        return Vec::new();
    };
    P::place_mut(ui).scroll = back.scroll;
    P::hold(ui, app, back.held)
}

/// A key typed into the query: the next hit from where the pane stood reached.
fn typed_in<P: Pane>(
    (key, mods): (Key, Modifiers),
    ui: &mut Ui,
    app: &AppState,
    (keymap, seen): (&Keymap, (&Hits, Metrics)),
) -> Vec<Command> {
    let Some(slash) = ui.slash.as_mut() else {
        return Vec::new();
    };
    let took = typing((key, mods), &mut slash.query, keymap);
    let mut sent = took.sent;
    if took.changed {
        sent.extend(refound::<P>(ui, app, seen));
    }
    sent
}

/// Every hit counted, and the one the search stands on among them.
fn counted<P: Pane>(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let counted = {
        let Some((grid, _)) = sighted::<P>(ui, app, seen.0, seen.1) else {
            return Vec::new();
        };
        let Some(slash) = ui.slash.as_ref() else {
            return Vec::new();
        };
        let laid = (P::laid(seen.0).cols, seen.1.now);
        let found = slash::every(&grid, &slash.found, slash.query.text(), laid);
        let at = slash
            .at
            .and_then(|(key, cols)| Some((grid.find(key)?, cols)));
        let nth = found
            .all
            .iter()
            .position(|(row, hit)| Some((*row, hit.cols)) == at);
        (nth.map_or(0, |one| one + 1), found)
    };
    if let Some(slash) = ui.slash.as_mut() {
        slash.count = Some((counted.0, counted.1.all.len()));
        slash.found = counted.1;
    }
    Vec::new()
}

/// The query changed: the next hit from where the pane stood reached, or the pane back there.
fn refound<P: Pane>(ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let jump = {
        let Some((grid, sight)) = sighted::<P>(ui, app, seen.0, seen.1) else {
            return Vec::new();
        };
        let Some(slash) = ui.slash.as_ref() else {
            return Vec::new();
        };
        let laid = (P::laid(seen.0).cols, seen.1.now);
        let back = &slash.back;
        let start = sight.seen(scrolled::<P>(sight, back.scroll)).start;
        let origin = back.held.and_then(|one| grid.find(one)).unwrap_or(start);
        let first = slash::first(&grid, origin, slash.query.text(), laid);
        first.map(|hit| slash::jump::<P>(ui, (&grid, sight), hit, None))
    };
    if let Some(jump) = jump {
        return jump.landed::<P>(ui, app);
    }
    let back = ui.slash.as_mut().map(|one| {
        one.at = None;
        one.back.clone()
    });
    let back = back.unwrap_or_default();
    P::place_mut(ui).scroll = back.scroll;
    P::hold(ui, app, back.held)
}

/// The hit after the one the search stands on, or before it, from the held row if it stands on none.
fn stepped<P: Pane>(
    forward: bool,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Jump> {
    let back = P::place(ui).clone();
    let slash = ui.slash.as_mut()?;
    if slash.pane != id::<P>() {
        (slash.pane, slash.at, slash.back) = (id::<P>(), None, back);
    }
    let ui = &*ui;
    let slash = ui.slash.as_ref()?;
    let (grid, sight) = sighted::<P>(ui, app, seen.0, seen.1)?;
    let laid = (P::laid(seen.0).cols, seen.1.now);
    let found = slash::every(&grid, &slash.found, slash.query.text(), laid);
    let standing = slash
        .at
        .and_then(|(key, cols)| Some((grid.find(key)?, cols.0)));
    let from = match standing {
        Some(at) => (at, false),
        None => {
            let start = sight.seen(scrolled::<P>(sight, P::place(ui).scroll)).start;
            let held = P::held(app, ui).and_then(|one| grid.find(one));
            ((held.unwrap_or(start), 0), true)
        }
    };
    let (hit, nth) = slash::next(&found.all, from, forward)?;
    Some(slash::jump::<P>(
        ui,
        (&grid, sight),
        hit,
        Some((nth, found)),
    ))
}

/// Pane `P`'s grid at the width it was laid, and the sight over it.
fn sighted<'a, P: Pane>(
    ui: &'a Ui,
    app: &'a AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Option<(Grid<P::Blocks<'a>>, Sight)> {
    let laid = P::laid(hits);
    let grid = P::grid(app, ui, laid.cols)?;
    let sight = Sight {
        rows: grid.len(),
        line: metrics.cell.height,
        room: laid.room.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    };
    Some((grid, sight))
}

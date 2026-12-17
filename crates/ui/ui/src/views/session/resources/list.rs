//! The Kubernetes list: titled by its kind and count, over the rows.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::{KubeKind, ObjectRow, WatchKey};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};

mod cells;
mod grid;
mod order;
mod pane;

pub use order::Kept;
pub(crate) use pane::ListPane;
pub(super) mod plan;

use self::grid::Listed;
use super::scope::{self, ResourcesUi};
use crate::Ui;
use crate::ctx::Ctx;
use crate::views::grid::{self as shared, Grid, Row, Span, drawn, paint};

/// The keys listed, the order of their rows, and the order's build.
type Ordered = (Vec<WatchKey>, Rc<Vec<(usize, usize)>>, u64);

fn ordered(app: &AppState, ui: &Ui) -> Option<Ordered> {
    let open = app.session.selected()?;
    let held = &ui.session.resources;
    let keys = scope::keys(app, open, held);
    let picked = (keys.as_slice(), held.search.text(), held.sort.as_ref());
    let (order, built) = held
        .kept
        .of(app, picked, || order::ordered(app, &keys, held));
    Some((keys, order, built))
}

/// The rows' uids, in the order the list draws them.
pub fn uids(app: &AppState, ui: &Ui) -> Vec<String> {
    let Some((keys, order, _)) = ordered(app, ui) else {
        return Vec::new();
    };
    let rows = resolved(app, &keys, &order);
    rows.into_iter().map(|(_, row)| row.uid.clone()).collect()
}

/// The kind listed and how many rows it holds.
pub(super) fn counted(app: &AppState, ui: &Ui) -> (Option<KubeKind>, usize) {
    let Some(open) = app.session.selected() else {
        return (None, 0);
    };
    let count = ordered(app, ui).map_or(0, |(_, order, _)| order.len());
    (scope::kind(app, open, &ui.session.resources), count)
}

/// The list at `cols` characters, its row count kept while its order stands.
fn grid_of<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Listed<'a>>> {
    let (keys, order, built) = ordered(app, ui)?;
    let held = &ui.session.resources;
    let kind = scope::kind(app, app.session.selected()?, held)?;
    let plan = plan::plan(app, &keys, &resolved(app, &keys, &order));
    let wide = grid::widths(&plan, held.widths.get(&kind.plural), cols);
    let store = &app.cluster.store;
    let shelf = |key| {
        store
            .watched(key)
            .map_or(&[][..], |one| one.rows.as_slice())
    };
    let listed = Listed {
        shelves: keys.iter().map(shelf).collect(),
        keys,
        order,
        plan,
        wide,
        names: scope::search(held).1,
        asked: match ui.asking() {
            Some(crate::Asking::Row(written)) => Some(written.uid.as_str()),
            _ => None,
        },
        logs: kind.kind == "Pod",
        syncs: kind.application(),
        app,
    };
    let starts = held.counted.of(built, || shared::count(&listed));
    Some(Grid::new(listed, starts))
}

/// Why no row shows, or the rows under their header.
pub(super) fn rows(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect) {
    let Some(open) = app.session.selected() else {
        return;
    };
    let held = &ui.session.resources;
    let keys = scope::keys(app, open, held);
    let [line, rest] = column_in(
        body,
        [Spec::default().height(ctx.tokens.line), Spec::fill()],
    );
    if let Some((said, role)) = standing(app, open, held, &keys) {
        return paint(ctx, line, &Row::of(vec![Span::thin(said, role)]));
    }
    let failing = keys
        .iter()
        .filter_map(|key| app.cluster.store.watched(key))
        .find_map(|one| one.failed.as_deref());
    match failing {
        Some(why) => {
            let said = format!("not live: {why} · trying again");
            paint(ctx, line, &Row::of(vec![Span::thin(said, Role::Warn)]));
            rows_under(ctx, app, ui, rest);
        }
        None => rows_under(ctx, app, ui, body),
    }
}

/// The header on the first line of `body`, the rows under it.
fn rows_under(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect) {
    let [head, rest] = column_in(
        body,
        [Spec::default().height(ctx.tokens.line), Spec::fill()],
    );
    if let Some((grid, _)) = drawn::<ListPane>(ctx, app, ui, rest) {
        let listed = &grid.blocks;
        let sorted = order::mark(&listed.plan, ui.session.resources.sort.as_ref());
        paint(ctx, head, &grid::header(&listed.plan, &listed.wide, sorted));
    }
}

/// `Pods`, from the kind's plural.
pub(super) fn plural(kind: &KubeKind) -> String {
    let mut letters = kind.plural.chars();
    letters
        .next()
        .map(|first| first.to_uppercase().chain(letters).collect())
        .unwrap_or_default()
}

/// Why no row shows yet, while none can: no kinds yet, a kind not served, a list pending or failed.
fn standing(
    app: &AppState,
    open: &Open,
    held: &ResourcesUi,
    keys: &[WatchKey],
) -> Option<(String, Role)> {
    let store = &app.cluster.store;
    if scope::held(open, held).is_empty() {
        return Some((
            "nothing picked: pick a context and a namespace above".into(),
            Role::Faint,
        ));
    }
    let kind = match scope::kind(app, open, held) {
        Some(kind) => kind,
        None => return Some(("reading the cluster's kinds…".into(), Role::Working)),
    };
    if keys.is_empty() {
        return Some((
            format!("no cluster in scope serves {}", kind.plural),
            Role::Faint,
        ));
    }
    let watched: Vec<_> = keys.iter().filter_map(|key| store.watched(key)).collect();
    if watched.iter().any(|one| one.synced) {
        return None;
    }
    match watched.iter().find_map(|one| one.failed.as_deref()) {
        Some(why) => Some((why.to_string(), Role::Bad)),
        None => Some((format!("listing {}…", kind.plural), Role::Working)),
    }
}

/// The rows an order names, as they stand.
fn resolved<'a>(
    app: &'a AppState,
    keys: &'a [WatchKey],
    order: &[(usize, usize)],
) -> Vec<(&'a WatchKey, &'a ObjectRow)> {
    let watched: Vec<_> = keys
        .iter()
        .map(|key| app.cluster.store.watched(key))
        .collect();
    let at = |(place, at): &(usize, usize)| {
        let row = watched.get(*place).copied().flatten()?.rows.get(*at)?;
        Some((&keys[*place], row))
    };
    order.iter().filter_map(at).collect()
}

//! The Kubernetes mode: the list or the object open, under one band on the ground.

pub(crate) mod aside;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::Attached;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::widgets::Search;

use super::ObjectView;
use super::opened::Opened;
use super::{list, pins, scope, tab};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::rule::tabbed;
use crate::views::grid::{Row, Span, paint};

/// The middle in `area`, a gutter as the conversation's at its sides.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let column = area.pad(Edges::xy(ctx.tokens.xl, ctx.tokens.sm));
    match ui.session.resources.tab() {
        Some(one) => object(ctx, app, ui, column, one),
        None => listed(ctx, app, ui, column),
    }
}

/// The band one grid row tall, and the room left under it.
fn banded(ctx: &mut Ctx, column: Rect) -> (Rect, Rect) {
    let tall = |height: f32| Spec::default().height(height);
    let [band, _, body] = column_in(
        column,
        [tall(ctx.tokens.line), tall(ctx.tokens.sm), Spec::fill()],
    );
    (band, body)
}

/// The find row over the band while it is up, the list's band, then its rows.
fn listed(ctx: &mut Ctx, app: &AppState, ui: &Ui, mut column: Rect) {
    let held = &ui.session.resources;
    if held.finding || !held.search.is_empty() {
        let search = Search::new(&held.search, Target::ResourceSearch, held.typing);
        let search = search.hint("name, or label=value");
        crate::views::session::diff::finder::row_over(ctx, &mut column, search, None);
    }
    let (band, body) = banded(ctx, column);
    if let Some(open) = app.session.selected() {
        list_band(ctx, app, ui, open, band);
    }
    list::rows(ctx, app, ui, body);
}

/// `PODS · 6  staging shop`, each context in its hue with its namespaces, then `[PIN]`.
fn list_band(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open, band: Rect) {
    let held = &ui.session.resources;
    let mut row = Row::blank();
    if let (Some(kind), count) = list::counted(app, ui) {
        let said = format!("{} · {count}", kind.plural.to_uppercase());
        row.push(Span::named(said, Role::Text));
    }
    let pairs = scope::held(open, held);
    for context in scope::shown_contexts(open, held) {
        chip(&mut row, app, context, &pairs);
    }
    if let Some(shown) = pins::shown(app, open, held) {
        let pinned = open.pins.contains(&shown);
        tabbed(&mut row.end, "PIN".into(), (pinned, Target::ResourcePin));
    }
    paint(ctx, band, &row);
}

/// A context in the hue Settings gives it, then its namespaces.
fn chip(row: &mut Row, app: &AppState, context: &str, pairs: &[Attached]) {
    let hue = app.config.cluster(context).map(|one| one.hue);
    let named = Span::named(context.to_string(), hue.map_or(Role::Faint, Role::Hue));
    row.push(Span::gap(2)).push(named);
    for one in pairs.iter().filter(|one| one.context == context) {
        row.push(Span::gap(1)).push(match one.namespace.as_deref() {
            Some(name) => Span::thin(name.to_string(), Role::Muted),
            None => Span::thin(super::WHOLE_NAME, Role::Faint),
        });
    }
}

/// The object's band over its view; the editor's search over the band while it shows.
fn object(ctx: &mut Ctx, app: &AppState, ui: &Ui, mut column: Rect, one: &Opened) {
    let view = ui.session.object_view().unwrap_or(one.view);
    if view.edits() {
        crate::views::session::diff::finder::above(ctx, &mut column, ui);
    }
    let argo = &one.argo;
    if view == ObjectView::Resources && (argo.finding || !argo.search.is_empty()) {
        let search = Search::new(&argo.search, Target::ArgoSearch, argo.typing).hint("name");
        crate::views::session::diff::finder::row_over(ctx, &mut column, search, None);
    }
    let (band, body) = banded(ctx, column);
    object_band(ctx, app, band, (one, view));
    tab::shown(ctx, body, app, (ui, one));
}

/// `api-0  pod · staging · shop  Running`, then `SYNC  REFRESH` and its views at the right.
fn object_band(ctx: &mut Ctx, app: &AppState, band: Rect, (one, shown): (&Opened, ObjectView)) {
    let object = one.link.read(app).map(|one| &**one);
    let link = &one.link;
    let mut where_ = vec![link.kind.kind.to_lowercase(), link.context.clone()];
    where_.extend(link.namespace.clone());
    let mut row = Row::of(vec![
        Span::named(link.name.as_str(), Role::Text),
        Span::gap(2),
        Span::thin(where_.join(" · "), Role::Faint),
    ]);
    tab::said(&mut row, object);
    if object.is_some_and(|one| one.app.is_some()) {
        tab::acts(&mut row.end);
    }
    for view in tab::views(object) {
        let label = view.label().to_uppercase();
        let chosen = (shown == *view, Target::ResourceView(*view));
        tabbed(&mut row.end, label, chosen);
    }
    paint(ctx, band, &row);
}

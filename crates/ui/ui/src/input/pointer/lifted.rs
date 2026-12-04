//! A chart card carried by its head or resized by its corner, and where it lands.

use groove_controllers::{AppState, Command, chart};
use groove_types::grid;
use groove_ui_kit::base::ctx::Metrics;

use crate::hit::{Hits, Target};
use crate::views::session::graphs::grid::{cells, laid, landing};
use crate::views::session::graphs::{ChartHit, Drag};
use crate::{Held, Ui};

/// A press on a card's head or corner takes hold of it.
pub(super) fn takes(
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    (hit, point): (ChartHit, (f32, f32)),
    metrics: Metrics,
) {
    let (id, sizing) = match hit {
        ChartHit::Grab(id) => (id, false),
        ChartHit::Size(id) => (id, true),
        _ => return,
    };
    let (Some(open), Some(area)) = (
        app.session.selected(),
        hits.rect_of(&Target::Chart(ChartHit::Grid)),
    ) else {
        return;
    };
    let Some((_, from)) = laid(open, None, false)
        .into_iter()
        .find(|(one, _)| *one == id)
    else {
        return;
    };
    let rect = cells(&metrics.tokens(), area, ui.session.graphs_scroll)
        .rect((from.x, from.y), (from.w, from.h));
    let corner = match sizing {
        true => (rect.right(), rect.bottom()),
        false => (rect.x, rect.y),
    };
    let grip = (point.0 - corner.0, point.1 - corner.1);
    ui.session.graphs.drag = Some(Drag {
        id,
        sizing,
        grip,
        from,
        to: from,
    });
    ui.session.graphs.cursor = None;
    ui.held = Some(Held::Chart);
}

/// The held card lands on the cells under the pointer.
pub(super) fn carried(ui: &mut Ui, hits: &Hits, point: (f32, f32), metrics: Metrics) {
    let Some(area) = hits.rect_of(&Target::Chart(ChartHit::Grid)) else {
        return;
    };
    let cells = cells(&metrics.tokens(), area, ui.session.graphs_scroll);
    if let Some(drag) = ui.session.graphs.drag.as_mut() {
        drag.to = landing(&cells, drag, point);
    }
}

/// The card let go: every card that moved saved at its new cells.
pub(super) fn dropped(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(drag) = ui.session.graphs.drag.take() else {
        return Vec::new();
    };
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let held: Vec<_> = open.charts.iter().map(|one| (one.id, one.place)).collect();
    let landed = grid::moved(&held, drag.id, drag.to);
    let places: Vec<_> = landed
        .into_iter()
        .filter(|one| !held.contains(one))
        .collect();
    if places.is_empty() {
        ui.session.graphs.selected = Some(drag.id);
        return Vec::new();
    }
    let session = open.session.id.clone();
    vec![Command::Chart(chart::Command::Place { session, places })]
}

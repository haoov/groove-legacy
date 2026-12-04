//! The graphs tab: the range every chart shares over the charts, each a card of its lines.

pub(crate) mod aside;
mod band;
mod card;
mod form;
pub(crate) mod grid;
mod state;
mod values;

pub use grid::Drag;
pub use state::{ChartHit, Form, Formed, GraphsUi, Metric, Placed};

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::cursor_tip;

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

/// The band, the form while one is typed, then the cards on their grid.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect) {
    let Some(open) = app.session.selected() else {
        return;
    };
    let body = super::cards::room(ctx, body);
    let tall = ctx.tokens.row + ctx.tokens.sm * 2.0;
    let [line, rest] = column_in(body, [Spec::default().height(tall), Spec::fill()]);
    band::draw(ctx, open, line, ctx.now);
    let rest = match &ui.session.graphs.form {
        Some(form) => {
            let high = form::height(ctx, form);
            let [held, rest] = column_in(rest, [Spec::default().height(high), Spec::fill()]);
            form::draw(ctx, held, form);
            rest
        }
        None => rest,
    };
    match open.charts.is_empty() {
        true => empty(ctx, rest),
        false => cards(ctx, app, (open, ui), rest),
    }
}

/// Each card at its cells; the one held drawn last, where it would land.
fn cards(ctx: &mut Ctx, app: &AppState, (open, ui): (&Open, &Ui), area: Rect) {
    let cells = grid::cells(&ctx.tokens, area, ui.session.graphs_scroll);
    let stacked = grid::stacked(&ctx.tokens, area);
    let drag = ui.session.graphs.drag.as_ref();
    let laid = grid::laid(open, drag, stacked);
    let bottom = laid.iter().map(|(_, at)| at.bottom()).max().unwrap_or(0);
    let tall = f32::from(bottom) * cells.row + ctx.app.cushion;
    ctx.app
        .hits
        .scrolls(Scroller::Graphs, (tall - area.h).max(0.0));
    ctx.hit(area, Target::Chart(ChartHit::Grid));
    let held = drag.map(|one| one.id);
    let (rest, lifted): (Vec<_>, Vec<_>) = laid.iter().partition(|(id, _)| Some(*id) != held);
    let mut tips = Vec::new();
    ctx.clipped(area, |ctx| {
        for (id, at) in rest.iter().chain(&lifted) {
            let Some(chart) = open.chart(*id) else {
                continue;
            };
            let slot = cells.rect((at.x, at.y), (at.w, at.h));
            let shown = card::Shown {
                movable: !stacked,
                lifted: Some(*id) == held,
            };
            tips.extend(card::draw(ctx, app, (open, ui), (chart, shown), slot));
        }
    });
    for one in tips {
        cursor_tip(ctx, (one.area, one.window), one.at, &one.lines);
    }
}

/// No chart yet: how one comes.
fn empty(ctx: &mut Ctx, area: Rect) {
    let [line, _] = column_in(
        area,
        [Spec::default().height(ctx.tokens.row * 2.0), Spec::fill()],
    );
    let said = "No chart yet. The agent adds one with chart_add; you add one with + Chart.";
    Label::new(said, ctx.styles.body(Role::Faint)).draw(ctx, line);
    ctx.hit(area, Target::Overview);
}

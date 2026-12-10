//! The Graphs mode's sidebar: the selected chart's lines, then the session's events in the range.

use groove_controllers::session_service::Open;
use groove_controllers::{AppState, chart};
use groove_gfx::Rect;
use groove_types::{Chart, TimelineKind};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::{Label, elide};
use groove_ui_kit::widgets::{Heading, flat_row};

use super::ChartHit;
use super::band::{MARKS, clock};
use super::card::{lines, plotted};
use super::values::{ranked, valued};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::cards::heading;

pub(crate) fn head(ctx: &mut Ctx, app: &AppState, row: Rect, shown: bool) {
    let held = app.session.selected().map_or(0, |one| one.charts.len());
    Heading::new(&format!("graphs · {held}"))
        .fold(shown)
        .draw(ctx, row);
}

pub(crate) fn body(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), open: &Open, at: &mut Rect) {
    let window = open.chart_range.window(ctx.now);
    let cursor = ui
        .session
        .graphs
        .cursor
        .filter(|one| (window.0..=window.1).contains(one));
    match ui.session.graphs.selected.and_then(|id| open.chart(id)) {
        Some(one) => {
            heading(ctx, at, &one.title);
            read(ctx, app, open, (one, cursor), at);
        }
        None => {
            let [line, rest] = column_in(*at, [Spec::tall(ctx.tokens.row * 2.0), Spec::fill()]);
            *at = rest;
            let said = "Click a chart to read its lines here.";
            Label::new(said, ctx.styles.small(Role::Faint)).draw(ctx, line);
        }
    }
    let events = chart::events(app, &open.session.id, window);
    heading(ctx, at, &format!("events · {}", events.len()));
    for one in &events {
        let (word, role) = match one.kind {
            TimelineKind::Push => MARKS[0],
            _ => MARKS[1],
        };
        let said = format!("{} {word} · {}", clock(one.at.seconds()), one.subject);
        pair(ctx, at, (&said, ""), role);
    }
}

/// Each line of `one` at the cursor, else its last value; hovering one lights it on the chart.
fn read(
    ctx: &mut Ctx,
    app: &AppState,
    open: &Open,
    (one, cursor): (&Chart, Option<i64>),
    at: &mut Rect,
) {
    let when = cursor.map_or("last".to_string(), |one| format!("at {}", clock(one)));
    let [line, rest] = column_in(*at, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *at = rest;
    Label::new(&when, ctx.styles.small(Role::Ghost)).draw(ctx, line);
    let read = plotted(app, open, one);
    let lines = lines(app, one, &read);
    for (index, value) in ranked(&lines, cursor)
        .into_iter()
        .take(groove_types::SERIES_MAX)
    {
        let line = &lines[index];
        let value = valued(value, &one.unit);
        let name = match line.name.is_empty() {
            true => one.title.as_str(),
            false => line.name.as_str(),
        };
        let [row, rest] = column_in(*at, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        *at = rest;
        flat_row(
            ctx,
            row,
            Target::Chart(ChartHit::Line(one.id, index)),
            false,
        );
        let mut copy = row;
        pair(ctx, &mut copy, (name, &value), line.role);
    }
}

/// One line: `name` at the left in `role`, `value` at the right.
fn pair(ctx: &mut Ctx, at: &mut Rect, (name, value): (&str, &str), role: Role) {
    let [mut line, rest] = column_in(*at, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *at = rest;
    let style = ctx.styles.small(Role::Text);
    Label::new(value, style).right(ctx, &mut line, 0.0);
    let style = ctx.styles.small(role);
    let cut = elide(ctx, name, &style, line.w);
    Label::new(&cut, style).draw(ctx, line);
}

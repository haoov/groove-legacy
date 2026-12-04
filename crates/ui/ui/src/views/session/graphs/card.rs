//! One chart's card: its title and contexts, its lines over the shared range, its query.

use groove_controllers::cluster_service::Plotted;
use groove_controllers::session_service::Open;
use groove_controllers::{AppState, chart};
use groove_gfx::{Edges, Rect};
use groove_types::{Chart, Hue, Series, TimelineKind, Timestamp};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::{Panel, from_bottom, from_right};
use groove_ui_kit::text::{Label, elide};
use groove_ui_kit::widgets::{Badge, Button, Depth, Drawn, Pane, Plot, grip, plot, short};

use super::ChartHit;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;

/// One line drawn: its series, its colour, and what the cursor's tip calls it.
pub(super) struct Line<'a> {
    pub series: &'a Series,
    pub role: Role,
    pub name: String,
}

/// How a card stands: whether it moves and resizes, and whether it is the one held.
#[derive(Debug, Clone, Copy)]
pub(super) struct Shown {
    pub movable: bool,
    pub lifted: bool,
}

/// A tip to draw once every card stands: the plot's area, its window, the moment, its lines.
pub(super) struct Tipped {
    pub area: Rect,
    pub window: (i64, i64),
    pub at: i64,
    pub lines: Vec<(String, String, Role)>,
}

pub(super) fn draw(
    ctx: &mut Ctx,
    app: &AppState,
    (open, ui): (&Open, &Ui),
    (one, shown): (&Chart, Shown),
    slot: Rect,
) -> Option<Tipped> {
    let depth = match shown.lifted {
        true => Depth::Floating,
        false => Depth::Raised,
    };
    let paned = Pane::new().depth(depth).headed(true).draw(ctx, slot);
    if ui.session.graphs.selected == Some(one.id) {
        let ring = Panel::default().border(ctx.styles.band_edge(Role::Accent));
        ring.draw(ctx, slot);
    }
    let (row, sm) = (ctx.tokens.row, ctx.tokens.sm);
    let head = paned.head.unwrap_or_default();
    let [body, foot] = column_in(paned.room, [Spec::fill(), Spec::default().height(row)]);
    if shown.movable {
        ctx.hit(head, Target::Chart(ChartHit::Grab(one.id)));
    }
    let read = plotted(app, open, one);
    let lines = lines(app, one, &read);
    heading(ctx, app, (one, &lines), head);
    let tip = charted(
        ctx,
        (app, open, ui),
        (one, &lines),
        body.pad(Edges::across(sm, sm)),
    );
    footed(ctx, one, &read, foot.pad(Edges::across(sm, sm)));
    if shown.movable {
        sized(ctx, one.id, slot);
    }
    tip
}

/// The lines over the range, the marks and the cursor; the tip it reads while the pointer is over it.
fn charted(
    ctx: &mut Ctx,
    (app, open, ui): (&AppState, &Open, &Ui),
    (one, lines): (&Chart, &[Line]),
    body: Rect,
) -> Option<Tipped> {
    let window = open.chart_range.window(Timestamp::now());
    let drawn: Vec<Drawn> = lines
        .iter()
        .map(|line| Drawn {
            points: &line.series.points,
            role: line.role,
        })
        .collect();
    let marks = marks(app, open, window);
    let cursor = ui
        .session
        .graphs
        .cursor
        .filter(|at| (window.0..=window.1).contains(at));
    let over = ui.hover == Some(Target::Chart(ChartHit::Plot(one.id)));
    let tip = cursor
        .filter(|_| over)
        .map(|at| (at, super::values::tip(one, lines, at)));
    let lit = match ui.hover {
        Some(Target::Chart(ChartHit::Line(chart, at))) if chart == one.id => Some(at),
        _ => None,
    };
    let laid = Plot {
        window,
        lines: &drawn,
        marks: &marks,
        cursor,
        lit,
    };
    let area = plot(ctx, body, &laid);
    ctx.hit(area, Target::Chart(ChartHit::Plot(one.id)));
    tip.map(|(at, lines)| Tipped {
        area,
        window,
        at,
        lines,
    })
}

/// The corner that resizes the card.
fn sized(ctx: &mut Ctx, id: i64, slot: Rect) {
    let (size, inset) = (ctx.tokens.icon, ctx.tokens.xs);
    let mut corner = slot.pad(Edges::all(inset));
    let line = from_bottom(&mut corner, size, 0.0);
    let mut line = line;
    let corner = from_right(&mut line, size, 0.0);
    grip(ctx, corner, Role::Ghost);
    ctx.hit(corner, Target::Chart(ChartHit::Size(id)));
}

/// Each context's read of the chart, those not read yet left out.
pub(super) fn plotted<'a>(
    app: &'a AppState,
    open: &Open,
    one: &Chart,
) -> Vec<(&'a str, &'a Plotted)> {
    let graphs = &app.cluster.store.graphs;
    let read = |context: &String| {
        let plot = (open.session.id.clone(), one.id, context.clone());
        let held = graphs.get(&plot)?;
        Some((
            app.config
                .cluster(context)
                .map_or("", |c| c.context.as_str()),
            held,
        ))
    };
    one.contexts.iter().filter_map(read).collect()
}

/// One context draws its series in turn through the hues; several draw each in its own hue.
pub(super) fn lines<'a>(
    app: &AppState,
    one: &Chart,
    read: &[(&str, &'a Plotted)],
) -> Vec<Line<'a>> {
    let several = one.contexts.len() > 1;
    let mut out = Vec::new();
    for (context, held) in read {
        let hue = app.config.cluster(context).map(|c| c.hue);
        for (at, series) in held.series.iter().enumerate() {
            let role = match (several, hue) {
                (true, Some(hue)) => Role::Hue(hue),
                _ => Role::Hue(Hue::ALL[(out.len() + at) % Hue::ALL.len()]),
            };
            let name = match several {
                true => format!("{context} {}", series.name()),
                false => series.name(),
            };
            out.push(Line { series, role, name });
        }
    }
    out
}

/// The title, its contexts each in its hue, the unit, then what it reads now and its buttons.
fn heading(ctx: &mut Ctx, app: &AppState, (one, lines): (&Chart, &[Line]), head: Rect) {
    let (xs, sm) = (ctx.tokens.xs, ctx.tokens.sm);
    let mut room = head.pad(Edges::across(sm, xs));
    let close = Button::icon(
        Mark::Close,
        0,
        Target::Chart(ChartHit::Remove(one.id)),
        Role::Faint,
    );
    close.right(ctx, &mut room, xs);
    let edit = Button::icon(
        Mark::Edit,
        0,
        Target::Chart(ChartHit::Edit(one.id)),
        Role::Faint,
    );
    edit.right(ctx, &mut room, sm);
    let stat = match lines {
        [line] => line
            .series
            .summary()
            .map(|s| format!("last {} · {}", short(s.last), s.trend.name())),
        _ => Some(format!("{} series", lines.len())),
    };
    if let Some(stat) = stat {
        Label::new(&stat, ctx.styles.small(Role::Muted)).right(ctx, &mut room, sm);
    }
    Label::new(&one.title, ctx.styles.label(Role::Text)).left(ctx, &mut room, sm);
    for context in &one.contexts {
        let role = app
            .config
            .cluster(context)
            .map_or(Role::Muted, |c| Role::Hue(c.hue));
        Badge::new(context, role).left(ctx, &mut room, xs);
    }
    if !one.unit.is_empty() {
        Label::new(&one.unit, ctx.styles.small(Role::Faint)).left(ctx, &mut room, sm);
    }
}

/// The session's pushes and cluster writes in the range, each in its colour.
fn marks(app: &AppState, open: &Open, window: (i64, i64)) -> Vec<(i64, Role)> {
    let events = chart::events(app, &open.session.id, window);
    let role = |kind| match kind {
        TimelineKind::Push => super::band::MARKS[0].1,
        _ => super::band::MARKS[1].1,
    };
    events
        .iter()
        .map(|one| (one.at.seconds(), role(one.kind)))
        .collect()
}

/// What each line reads at the cursor.
/// Who put it here and its query; or why its last read failed, and what the cap left out.
fn footed(ctx: &mut Ctx, one: &Chart, read: &[(&str, &Plotted)], foot: Rect) {
    let mut room = foot;
    Badge::new(one.origin.name(), Role::Faint).left(ctx, &mut room, ctx.tokens.sm);
    let failed = read
        .iter()
        .find_map(|(context, held)| Some((context, held, held.failed.as_ref()?)));
    let dropped: usize = read.iter().map(|(_, held)| held.dropped).sum();
    let (said, role) = match failed {
        Some((context, held, e)) if held.refused() => (
            format!("{context}: {} · edit the query", e.message),
            Role::Bad,
        ),
        Some((context, held, e)) => {
            let wait = (held.due - Timestamp::now().seconds()).max(0);
            (
                format!("{context}: {} · again in {wait} s", e.message),
                Role::Bad,
            )
        }
        None if dropped > 0 => (
            format!("{dropped} more series left out · narrow the query"),
            Role::Warn,
        ),
        None => (one.promql.clone(), Role::Faint),
    };
    let style = ctx.styles.small(role);
    let cut = elide(ctx, &said, &style, room.w);
    Label::new(&cut, style).draw(ctx, room);
}

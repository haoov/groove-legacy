//! The finder: a box over the window, the query, the sources as tabs, the hits and a preview.

mod preview;

use groove_controllers::AppState;
use groove_gfx::{Align, Edges, Rect};

use crate::ctx::Ctx;
use crate::finder::{Finder, Hit, Line, Source, lines};
use crate::hit::Target;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::{band, hairline, side_rule};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{
    Badge, Corner, Depth, Lead, Pane, Row, Side, Tab, dimmed, focus_ring, glass_list, panel_at,
    stepped_input, tab_group,
};

/// The box at the window's middle, a margin around it, as wide as the board at most.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &crate::Ui, finder: &Finder) {
    let place = ctx.window.pad(Edges::all(ctx.tokens.modal_top));
    let wide = place.w.min(ctx.tokens.board);
    let place = place.align((wide, place.h), Align::Center, Align::Start);
    dimmed(ctx, false);
    let pane = Pane::new().depth(Depth::Floating);
    let rect = panel_at(
        ctx,
        (place.x, place.y),
        Corner::TopLeft,
        (place.w, place.h),
        pane,
    )
    .rect;
    ctx.hit(rect, Target::Finder);
    focus_ring(ctx, rect);
    let row = |height: f32| Spec::default().height(height);
    let query = ctx.tokens.bar + ctx.tokens.xs * 2.0;
    let [line, tabs, body] = column_in(rect, [row(query), row(ctx.tokens.bar), Spec::fill()]);
    query_line(ctx, app, finder, line);
    let edge = ctx.styles.panel_edge();
    hairline(ctx, line, edge);
    sources(ctx, tabs, finder.source);
    hairline(ctx, tabs, edge);
    let [list, shown] = row_in(body, [Spec::fill(), Spec::fill()]);
    side_rule(ctx, body, shown.x, edge);
    if finder.source == Source::Cluster {
        return cluster(ctx, app, (ui, finder), (list, shown));
    }
    hits(ctx, app, finder, list);
    preview::draw(ctx, app, finder, shown);
}

/// The contexts at the left, the namespaces of the one held at the right; the query narrows the
/// column the cursor stands in.
fn cluster(
    ctx: &mut Ctx,
    app: &AppState,
    (ui, finder): (&crate::Ui, &Finder),
    (left, right): (Rect, Rect),
) {
    use crate::finder::{context_lines, kube_lines, kube_ticked, namespace_lines};
    let held = &ui.session.resources;
    let query = finder.query.text().replace(char::is_whitespace, "");
    let (on_left, on_right) = match finder.side {
        true => ("", query.as_str()),
        false => (query.as_str(), ""),
    };
    let scoped = context_lines(app, on_left);
    let (contexts, on) = (kube_lines(app, &scoped), kube_ticked(app, held, &scoped));
    let at = match finder.side {
        true => finder.held_at(app),
        false => finder.selected,
    };
    let list = List {
        held: Some(at),
        query: on_left,
        ticked: &on,
    };
    listed(ctx, left, &contexts, list, &|i| {
        Target::FinderSide(false, i)
    });
    let Some(context) = finder.context(app) else {
        let line = right.pad(Edges::all(ctx.tokens.md));
        let said = "Not shown: SPACE or ENTER shows this context, its whole cluster.";
        Label::new(said, ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
    };
    let scoped = namespace_lines(app, &context, on_right, finder.recent_of(Source::Cluster));
    let (namespaces, on) = (kube_lines(app, &scoped), kube_ticked(app, held, &scoped));
    let list = List {
        held: finder.side.then_some(finder.selected),
        query: on_right,
        ticked: &on,
    };
    listed(ctx, right, &namespaces, list, &|i| {
        Target::FinderSide(true, i)
    });
}

/// The input of the source up; on TEXT, a badge at its end names the FILES query narrowing it.
fn query_line(ctx: &mut Ctx, app: &AppState, finder: &Finder, line: Rect) {
    let mut room = line.pad(Edges {
        right: ctx.tokens.md,
        ..Edges::xy(0.0, ctx.tokens.xs)
    });
    let paths = finder.paths.text().trim();
    let narrowed = finder.source == Source::Text && !paths.is_empty();
    if narrowed {
        let count = crate::finder::listed_paths(app, paths).len();
        let said = format!("files: {paths} \u{b7} {count}");
        Badge::new(&said, Role::Accent)
            .mark(Mark::File)
            .right(ctx, &mut room, ctx.tokens.sm);
    }
    let hint = match finder.source {
        Source::Text if narrowed => "text in the files FILES lists".to_string(),
        Source::Text => "text in every file".to_string(),
        Source::Files if !finder.ticked.is_empty() => {
            format!("files \u{b7} {} ticked", finder.ticked.len())
        }
        source => source.label().to_string(),
    };
    let typed = (
        finder.input().text(),
        finder.input().before(),
        Some(hint.as_str()),
    );
    stepped_input(ctx, room, Lead::Mark(Mark::Search), typed);
}

/// Each source as a tab, the one searched held.
fn sources(ctx: &mut Ctx, line: Rect, on: Source) {
    let mut room = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let tabs = Source::ALL
        .iter()
        .map(|one| Tab::new(one.label(), Target::FinderSource(*one), *one == on))
        .collect();
    tab_group(ctx, &mut room, tabs, (Side::Left, 0.0));
}

/// The hits of the source up.
fn hits(ctx: &mut Ctx, app: &AppState, finder: &Finder, rect: Rect) {
    let all = lines(
        app,
        finder.source,
        finder.input().text(),
        finder.recent_of(finder.source),
    );
    let query = finder.input().text().replace(char::is_whitespace, "");
    let list = List {
        held: Some(finder.selected),
        query: &query,
        ticked: &finder.ticked,
    };
    listed(ctx, rect, &all, list, &Target::FinderHit);
}

/// How a column of hits reads: the hit held, what the query lights, the hits ticked.
struct List<'a> {
    held: Option<usize>,
    query: &'a str,
    ticked: &'a [String],
}

/// The hits under their sections, the one held kept in view; each answers `target` with its index.
fn listed(
    ctx: &mut Ctx,
    rect: Rect,
    all: &[Line],
    list: List<'_>,
    target: &dyn Fn(usize) -> Target,
) {
    let room = rect.pad(Edges::xy(0.0, ctx.tokens.xs));
    if all.is_empty() {
        let line = room.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        Label::new("Nothing found", ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
    }
    let fits = ((room.h / ctx.tokens.glass_row).floor() as usize).max(1);
    let at = held_line(all, list.held.unwrap_or(0));
    let first = at.saturating_sub(fits - 1);
    let shown = &all[first..all.len().min(first + fits)];
    let found: Vec<_> = shown.iter().map(|line| lit(line, list.query)).collect();
    let lead = lead(ctx);
    let mut index = all[..first]
        .iter()
        .filter(|one| matches!(one, Line::Hit(_)))
        .count();
    let mut rows = Vec::new();
    for (line, ranges) in shown.iter().zip(&found) {
        rows.push(match line {
            Line::Head(head) => Row::new(ctx.tokens.md, head, ctx.styles.heading(Role::Faint)),
            Line::Hit(hit) => {
                let ticked = list.ticked.contains(&hit.key);
                let row = hit_row(ctx, (hit, lead), ranges, ticked).target(target(index));
                index += 1;
                row
            }
        });
    }
    glass_list(ctx, room, &rows, list.held.map(|_| at - first));
    marked(ctx, room, shown);
}

/// Where a hit's label starts: after the column of status letters.
fn lead(ctx: &mut Ctx) -> f32 {
    let style = ctx.styles.small(Role::Faint);
    ctx.tokens.md + ctx.measure("M", &style) + ctx.tokens.sm
}

/// Each file's status letter in its colour, as the change list shows it, and the hit's note.
fn marked(ctx: &mut Ctx, room: Rect, shown: &[Line]) {
    let tall = ctx.tokens.glass_row;
    for (at, line) in shown.iter().enumerate() {
        let Line::Hit(hit) = line else { continue };
        let row =
            band(room, at as f32 * tall, tall).pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        if let Some(status) = hit.status {
            let role = crate::views::session::files::status_role(status);
            let letter = status.letter().to_string();
            Label::new(&letter, ctx.styles.small(role)).draw(ctx, row);
        }
        if !hit.note.is_empty() {
            let mut end = row;
            Label::new(&hit.note, ctx.styles.small(Role::Faint)).right(ctx, &mut end, 0.0);
        }
    }
}

/// The line the selected hit stands on, headings counted.
fn held_line(all: &[Line], selected: usize) -> usize {
    let hits = all
        .iter()
        .enumerate()
        .filter(|(_, one)| matches!(one, Line::Hit(_)));
    hits.map(|(at, _)| at).nth(selected).unwrap_or(0)
}

fn lit(line: &Line, query: &str) -> Vec<std::ops::Range<usize>> {
    match line {
        Line::Hit(hit) if !query.is_empty() => groove_types::spans(&hit.label, &[query]),
        _ => Vec::new(),
    }
}

fn hit_row<'a>(
    ctx: &Ctx,
    (hit, lead): (&'a Hit, f32),
    found: &'a [std::ops::Range<usize>],
    ticked: bool,
) -> Row<'a, Target> {
    let styles = &ctx.styles;
    let row = Row::new(
        lead,
        &hit.label,
        styles.label(hit.hue.unwrap_or(Role::Text)),
    );
    let row = row.lit(found, styles.label(Role::Accent));
    match ticked {
        true => row.mark(Mark::Read).tint(styles.color(Role::Ok)),
        false => row,
    }
}

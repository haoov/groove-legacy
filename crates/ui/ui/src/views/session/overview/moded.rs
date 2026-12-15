//! The Overview mode: the session's title and its task's page, the task on a card, the session's plan, then each repo apart with its
//! worktrees in rows, each card folding on its head, scrolled on the ground.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::{Repo, Task, Worktree};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::mid_rule;
use groove_ui_kit::widgets::cap;

use super::{alerts, task};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Scroller;
use crate::views::session::cards::{self, card, titled};
use groove_ui_kit::widgets::Origin;

pub mod aside;
pub(crate) mod plan;
mod repo;

/// One block of the Overview, top to bottom; a card's last field says it stands open.
enum Block<'a> {
    /// The session's title, and what opens its task's page.
    Head(Option<&'a str>),
    /// The task, its body as tall as it lays out.
    Task(&'a Task, Option<&'a str>, f32, bool),
    /// A maintenance task's alerts, as tall as they lay out.
    Alerts(f32, bool, Option<&'a str>),
    /// The session's plan under RESUME's summary, as tall as it lays out.
    Plan(
        f32,
        bool,
        Option<&'a crate::views::session::plan::Planning>,
        Option<usize>,
    ),
    /// The rule over the repos, with how many.
    Repos(usize),
    Repo(&'a Repo, Vec<&'a Worktree>, bool),
}

const TASK: &str = "task";

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let Some(open) = app.session.selected() else {
        return;
    };
    let wide = cards::room(ctx, area).w;
    let blocks = blocks(ctx, (app, ui), open, wide);
    let tall: Vec<f32> = blocks.iter().map(|one| height(ctx, one)).collect();
    cards::column(
        ctx,
        (ui, area, Scroller::Overview),
        &tall,
        |ctx, at, rect| {
            drawn(ctx, app, open, (area, rect), &blocks[at]);
        },
    );
}

/// The session's blocks: its task, its plan, then its repos.
fn blocks<'a>(
    ctx: &mut Ctx,
    (app, ui): (&'a AppState, &'a Ui),
    open: &'a Open,
    wide: f32,
) -> Vec<Block<'a>> {
    let shown = |key: &str| cards::shown(ui, key);
    let worked = app.task.worked(&open.session);
    let mut out = vec![Block::Head(worked.and_then(|one| one.url.as_deref()))];
    if let Some(one) = worked {
        let body = app
            .task
            .body(&one.short_id)
            .filter(|one| !one.trim().is_empty());
        let tall = body.map_or(0.0, |text| task::body_height(ctx, text, inner(ctx, wide)));
        out.push(Block::Task(one, body, tall, shown(TASK)));
    }
    if open.state.maintenance {
        let shown = shown(alerts::KEY);
        let unfolded = ui.session.alert.as_deref();
        let tall = alerts::height(ctx, (app, open), unfolded, (wide, shown));
        out.push(Block::Alerts(tall, shown, unfolded));
    }
    let planned = shown(plan::KEY);
    let tall = plan::height(ctx, open, wide, planned);
    let carried = matches!(ui.held, Some(crate::Held::Step { .. }));
    let drop = ui.session.step_drop.filter(|_| carried);
    out.push(Block::Plan(
        tall,
        planned,
        ui.session.planning.as_ref(),
        drop,
    ));
    out.push(Block::Repos(open.repos.len()));
    for one in &open.repos {
        let held = open.worktrees.iter().filter(|w| w.repo == one.id).collect();
        out.push(Block::Repo(one, held, shown(one.id.as_str())));
    }
    out
}

/// The width `body_height` takes for a body drawn across a card `wide`.
fn inner(ctx: &Ctx, wide: f32) -> f32 {
    wide + ctx.tokens.md * 2.0
}

fn height(ctx: &Ctx, one: &Block) -> f32 {
    let (bar, row, md) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.md);
    match one {
        Block::Task(_, None, _, _) | Block::Task(.., false) => bar + row + md * 2.0,
        Block::Task(_, Some(_), body, true) => bar + row + body + md * 2.0 + md,
        Block::Plan(tall, ..) | Block::Alerts(tall, ..) => *tall,
        Block::Repos(_) => row,
        Block::Head(_) => bar,
        Block::Repo(.., false) => bar,
        Block::Repo(_, held, true) => bar + held.len().max(1) as f32 * row,
    }
}

fn drawn(ctx: &mut Ctx, app: &AppState, open: &Open, (area, rect): (Rect, Rect), one: &Block) {
    match one {
        Block::Head(page) => {
            let mark = crate::about::about(app, open).mark();
            crate::views::session::header::titled_rest(ctx, rect, (open, mark), *page);
        }
        Block::Task(task, body, _, shown) => {
            tasked(ctx, (area, rect), task, body.filter(|_| *shown), *shown)
        }
        Block::Plan(_, shown, planning, drop) => {
            plan::draw(ctx, open, (*planning, *drop), (rect, *shown))
        }
        Block::Alerts(_, shown, unfolded) => {
            alerts::draw(ctx, (app, open), *unfolded, (rect, *shown))
        }
        Block::Repos(count) => {
            let mut line = rect;
            cap(ctx, &mut line, &format!("repos · {count}"), Role::Faint);
            mid_rule(ctx, line, ctx.styles.panel_edge());
        }
        Block::Repo(one, held, shown) => repo::draw(ctx, app, open, rect, (one, held, *shown)),
    }
}

/// The task on a card: its source, its title, its body while open.
fn tasked(ctx: &mut Ctx, (area, rect): (Rect, Rect), task: &Task, body: Option<&str>, shown: bool) {
    let (mut top, mut room) = card(ctx, rect, Origin::Groove, (TASK, shown));
    let source = format!("task · {}", task.short_id);
    cap(ctx, &mut top, &source, Role::Faint);
    titled(ctx, &mut room, &task.title);
    if let Some(text) = body {
        task::body(ctx, area, room, text);
    }
}

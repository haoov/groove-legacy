//! One row of the Overview's grid, drawn by what it shows.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::markdown;
use groove_ui_kit::widgets::lead;

use super::grid::{INSET, Line, Row, Rule};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::rule::{Named, Piece, pieces, put, rule};
use crate::views::session::agent_pane::parts::{after, cells, cut};

mod plan;
mod repo;

pub(super) fn draw(ctx: &mut Ctx, (app, open): (&AppState, &Open), line: Rect, row: &Row) {
    let inset = after(ctx, line, INSET);
    match &row.line {
        Line::Blank => {}
        Line::Head(page) => head(ctx, (app, open), line, *page),
        Line::Rule(one) => ruled(ctx, open, line, *one),
        Line::Title(text) => put(ctx, line, (INSET, text), (Role::Text, true)),
        Line::Words(text, role) => cut(ctx, inset, text, *role),
        Line::Prose(rows, at, role) => {
            let link = |url: &str| Target::Link(url.to_string());
            markdown::thin_row(ctx, inset, &rows[*at], *role, &link);
        }
        Line::Summed => plan::summed(ctx, line, &open.plan),
        Line::Meter => plan::meter(ctx, line, &open.plan),
        Line::Step(step, planning, landing) => plan::step(ctx, line, (step, *planning), *landing),
        Line::Add(planning) => plan::add(ctx, line, *planning),
        Line::Repo(one, shown) => repo::head(ctx, line, (one, *shown)),
        Line::Worktree(one) => repo::worktree(ctx, (app, open), line, one),
    }
}

/// The session's mark and its title, cut to fit, then `↗` to its task's page.
fn head(ctx: &mut Ctx, (app, open): (&AppState, &Open), line: Rect, page: Option<&str>) {
    let mark = crate::about::about(app, open).mark();
    let mut room = cells(ctx, line, (0, 2));
    lead(ctx, &mut room, mark, Role::Faint);
    let cols = (line.w / crate::views::session::agent_pane::parts::cell(ctx)) as usize;
    let room = cols.saturating_sub(2 + if page.is_some() { 2 } else { 0 });
    let title = clipped(&open.session.title, room);
    let wide = title.chars().count();
    put(ctx, line, (2, &title), (Role::Text, true));
    if let Some(url) = page {
        let out = vec![(
            "↗".to_string(),
            Role::Faint,
            Some(Target::TaskPage(url.into())),
        )];
        pieces(ctx, line, 2 + wide + 1, out);
    }
}

/// `text` cut to `cols` characters, `…` where it was cut.
pub(super) fn clipped(text: &str, cols: usize) -> String {
    match text.chars().count() > cols {
        true => {
            let kept: String = text.chars().take(cols.saturating_sub(1)).collect();
            format!("{kept}…")
        }
        false => text.to_string(),
    }
}

fn ruled(ctx: &mut Ctx, open: &Open, line: Rect, one: Rule) {
    let mut end: Vec<Piece> = Vec::new();
    let (key, title, role, shown) = match one {
        Rule::Task(task, shown) => {
            let title = format!("TASK · {}", task.short_id);
            (super::grid::TASK, title, Role::Faint, shown)
        }
        Rule::Plan(shown) => {
            end = plan::acts(open);
            let title = format!("PLAN{}", plan::state(ctx, &open.plan));
            (super::grid::PLAN, title, Role::Accent, shown)
        }
        Rule::Repos(count, shown) => {
            let title = format!("REPOS · {count}");
            (super::grid::REPOS, title, Role::Faint, shown)
        }
    };
    let named = Named {
        key,
        title: &title,
        role,
        open: shown,
    };
    rule(ctx, line, named, end);
}

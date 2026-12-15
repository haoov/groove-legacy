//! A repo's row and its worktrees': `feat/x   ↑3 •12 +4   !156  ● comments  ● ci   ✎ 2`.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::{Repo, Worktree, WorktreeDelivery};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::flat_row;

use super::clipped;
use crate::components::delivery::{ci_said, ended, of_state, review_said};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::rule::{Piece, pieces, put};
use crate::views::session::agent_pane::parts::{cell, cells};
use crate::views::session::overview::grid::{INSET, TREE};

/// `▾ project  remote`, the fold and the name a click that folds it.
pub(super) fn head(ctx: &mut Ctx, line: Rect, (repo, open): (&Repo, bool)) {
    let fold = if open { "▾" } else { "▸" };
    put(ctx, line, (INSET, fold), (Role::Faint, false));
    put(ctx, line, (INSET + 2, &repo.project), (Role::Text, true));
    let named = INSET + 2 + repo.project.chars().count();
    let at = cells(ctx, line, (INSET, named - INSET));
    ctx.hit(at, Target::CardFold(repo.id.as_str().to_string()));
    put(
        ctx,
        line,
        (named + 2, repo.id.as_str()),
        (Role::Faint, false),
    );
}

/// The branch, what git counts, then its MR; the row a click that picks the worktree.
pub(super) fn worktree(ctx: &mut Ctx, (app, open): (&AppState, &Open), line: Rect, one: &Worktree) {
    flat_row(ctx, line, Target::Worktree(one.id.clone()), false);
    let delivery = app.delivery.row(&one.id, open.status_of(&one.id));
    let told = said(&delivery);
    let wide: usize = told.iter().map(|(text, ..)| text.chars().count()).sum();
    let cols = (line.w / cell(ctx)) as usize;
    let room = cols.saturating_sub(TREE + wide + 1);
    let branch = clipped(&one.branch, room);
    put(ctx, line, (TREE, &branch), (Role::Muted, false));
    pieces(ctx, line, TREE + branch.chars().count(), told);
}

/// What follows the branch: the counts git gives, then the MR, its review, its run, its notes.
fn said(delivery: &WorktreeDelivery) -> Vec<Piece> {
    let status = delivery.status;
    let mut out: Vec<Piece> = Vec::new();
    let counts = [
        ("↑", status.ahead, Role::Working),
        ("↓", status.behind, Role::Ghost),
        ("+", status.staged, Role::Ok),
        ("•", status.modified, Role::Warn),
    ];
    let shown: Vec<_> = counts.iter().filter(|(_, count, _)| *count > 0).collect();
    for (at, (mark, count, role)) in shown.iter().enumerate() {
        let gap = if at == 0 { "   " } else { " " };
        out.push((format!("{gap}{mark}{count}"), *role, None));
    }
    let Some(mr) = delivery.mr.as_ref() else {
        return out;
    };
    let role = if delivery.stale {
        Role::Ghost
    } else {
        of_state(mr.state)
    };
    out.push(("   ".into(), Role::Faint, None));
    out.push((mr.named(), role, Some(Target::MrPage(mr.url.clone()))));
    let words = match ended(mr.state) {
        Some(one) => vec![one],
        None => {
            let review = mr.review.map(review_said);
            let ci = delivery.ci.map(ci_said);
            review.into_iter().chain(ci).collect()
        }
    };
    for (word, role) in words {
        out.push(("  ● ".into(), role, None));
        out.push((word.into(), role, None));
    }
    if delivery.notes > 0 {
        out.push(("   ✎ ".into(), Role::Faint, None));
        out.push((delivery.notes.to_string(), Role::Faint, None));
    }
    out
}

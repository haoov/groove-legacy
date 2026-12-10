//! One repo apart on its card: its name and remote, then a row each worktree while open.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::{Repo, Worktree};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::top_rule;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::flat_row;

use crate::components::worktree_row;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::cards;
use groove_ui_kit::widgets::Origin;

/// The card: the repo's head, then a row each worktree while open.
pub(super) fn draw(
    ctx: &mut Ctx,
    app: &AppState,
    open: &Open,
    rect: Rect,
    (repo, held, shown): (&Repo, &[&Worktree], bool),
) {
    let (mut top, mut room) = cards::card(ctx, rect, Origin::Groove, (repo.id.as_str(), shown));
    Label::new(&repo.project, ctx.styles.label(Role::Text)).left(ctx, &mut top, ctx.tokens.md);
    Label::new(repo.id.as_str(), ctx.styles.small(Role::Faint)).draw(ctx, top);
    if !shown {
        return;
    }
    if held.is_empty() {
        let [line, rest] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        room = rest;
        let line = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        Label::new("No worktree.", ctx.styles.body(Role::Faint)).draw(ctx, line);
    }
    for one in held {
        let delivery = app.delivery.row(&one.id, open.status_of(&one.id));
        let [line, rest] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        room = rest;
        top_rule(ctx, line, ctx.styles.panel_edge());
        flat_row(ctx, line, Target::Worktree(one.id.clone()), false);
        worktree_row::draw(ctx, line, one, Some(&delivery));
    }
}

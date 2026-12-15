//! The session's title at the Overview's head, and the worktree Change follows.

use groove_controllers::session_service::Open;
use groove_gfx::Rect;

use crate::ctx::Ctx;
use crate::hit::{Picks, Target};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::text::{elide, row};

/// How wide `groove · feat/x` stands whole, its padding counted.
pub(super) fn worktree_wide(ctx: &mut Ctx, open: &Open) -> f32 {
    let (repo, branch) = named(open);
    let said = format!("{repo} · {branch}");
    ctx.measure(&said, &ctx.styles.code(Role::Faint)) + ctx.tokens.sm * 2.0
}

/// `groove · feat/x`, the worktree every tab follows; a click picks another.
pub(super) fn worktree_of(ctx: &mut Ctx, room: Rect, open: &Open) {
    let (repo, branch) = named(open);
    let said = format!("{repo} · {branch}");
    let style = ctx.styles.code(Role::Faint);
    let pad = ctx.tokens.sm;
    let text = elide(ctx, &said, &style, (room.w - pad * 2.0).max(0.0));
    let fixed = |width: f32| Spec::default().width(width);
    let wide = ctx.measure(&text, &style) + pad * 2.0;
    let [slot, _] = row_in(room, [fixed(wide), Spec::fill()]);
    groove_ui_kit::widgets::glass_hoverable(ctx, slot, Target::Picker(Picks::Branch));
    row(ctx, slot, pad, &text, style);
}

/// The repo and the branch the line names, each as it stands or as what it lacks.
fn named(open: &Open) -> (&str, &str) {
    let repo = open.selected_repo().map(|r| r.project.as_str());
    let branch = open.selected_worktree().map(|w| w.branch.as_str());
    (repo.unwrap_or("no repo"), branch.unwrap_or("no worktree"))
}

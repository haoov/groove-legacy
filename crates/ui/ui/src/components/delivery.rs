//! What a worktree's MR looks like in one line: its number, its checks, its notes.

use groove_gfx::Rect;
use groove_types::{CiState, MrState, ReviewState};

use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row;

/// `!44` at `x` in `line`, in `role`, lit and underlined under the pointer, opening the MR's page.
pub fn mr_link(ctx: &mut Ctx, line: Rect, x: f32, (name, url, role): (&str, &str, Role)) -> Rect {
    let target = Target::MrPage(url.to_string());
    let hovered = ctx.hovered(&target);
    let style = ctx.styles.small(if hovered { Role::Text } else { role });
    let width = ctx.measure(name, &style);
    let link = groove_ui_kit::shape::span(line, x, width);
    row(ctx, link, 0.0, name, style);
    if hovered {
        groove_ui_kit::shape::underline(ctx, link, style.size, style.color);
    }
    ctx.hit(link, target);
    link
}

pub fn review_said(review: ReviewState) -> (&'static str, Role) {
    match review {
        ReviewState::Approved => ("approved", Role::Ok),
        ReviewState::Commented => ("comments", Role::Attention),
        ReviewState::ChangesRequested => ("changes", Role::Bad),
        ReviewState::Requested => ("review", Role::Attention),
    }
}

/// The run as `ci` in its state's colour.
pub(crate) fn ci_said(ci: CiState) -> (&'static str, Role) {
    let role = match ci {
        CiState::Success => Role::Ok,
        CiState::Failed => Role::Bad,
        CiState::Running | CiState::Pending => Role::Attention,
        CiState::Canceled | CiState::Skipped | CiState::Unknown => Role::Ghost,
    };
    ("ci", role)
}

/// The colour an MR's own state carries.
pub(crate) fn of_state(state: MrState) -> Role {
    match state {
        MrState::Open => Role::Working,
        MrState::Merged => Role::Merged,
        MrState::Closed => Role::Ghost,
    }
}

/// The badge an MR that is no longer open carries in place of its review and its run.
pub(crate) fn ended(state: MrState) -> Option<(&'static str, Role)> {
    match state {
        MrState::Open => None,
        MrState::Merged => Some(("merged", Role::Merged)),
        MrState::Closed => Some(("closed", Role::Ghost)),
    }
}

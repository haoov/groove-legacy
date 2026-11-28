//! The MR's sidebar: its facts, then its pipeline's row, tinted in its state.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::{CiState, ReviewState};
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{from_top, ground};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::cap;

use crate::ctx::Ctx;
use crate::views::session::cards;

pub fn body(ctx: &mut Ctx, app: &AppState, room: &mut Rect) {
    let Some(read) = super::read(app) else {
        return;
    };
    let details = &read.details;
    let review = details.review().map(said);
    let draft = details.draft.then_some("draft");
    let facts = [
        Some(("state", details.state.as_str(), Role::Accent)),
        draft.map(|one| ("draft", one, Role::Faint)),
        Some(("author", details.author.as_str(), Role::Text)),
        Some(("branch", details.source_branch.as_str(), Role::Text)),
        Some(("into", details.target_branch.as_str(), Role::Text)),
        review.map(|(word, role)| ("review", word, role)),
    ];
    let mut side = room.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    for one in facts.into_iter().flatten() {
        cards::field(ctx, &mut side, one);
    }
    from_top(room, side.y - room.y, 0.0);
    let Some(ci) = read.ci.as_ref() else {
        return;
    };
    from_top(room, ctx.tokens.md, 0.0);
    let line = from_top(room, ctx.tokens.row, 0.0);
    let role = ci_role(ci.state);
    if role != Role::Faint {
        ground(ctx, line, Ground::RowTint(role));
    }
    let mut line = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    if ci.state == CiState::Failed && details.mine {
        super::fix(ctx, &mut line, super::MrAct::FixCi);
    }
    Label::new(ci.state.label(), ctx.styles.log(role)).right(ctx, &mut line, ctx.tokens.sm);
    let named = match numbered(&ci.url) {
        Some(id) => format!("pipeline · #{id}"),
        None => "pipeline".to_string(),
    };
    cap(ctx, &mut line, &named, Role::Ghost);
}

/// The pipeline's number, where its page ends on one.
fn numbered(url: &str) -> Option<&str> {
    let last = url.trim_end_matches('/').rsplit('/').next()?;
    (!last.is_empty() && last.chars().all(|c| c.is_ascii_digit())).then_some(last)
}

/// Where its review stands, in its colour.
fn said(state: ReviewState) -> (&'static str, Role) {
    match state {
        ReviewState::Approved => ("approved", Role::Ok),
        ReviewState::ChangesRequested => ("changes asked", Role::Bad),
        ReviewState::Commented => ("commented", Role::Muted),
        ReviewState::Requested => ("asked", Role::Attention),
    }
}

/// A pipeline's colour: green passed, red failed, blue while it runs, faint else.
pub(crate) fn ci_role(state: CiState) -> Role {
    match state {
        CiState::Success => Role::Ok,
        CiState::Failed => Role::Bad,
        CiState::Pending | CiState::Running => Role::Working,
        _ => Role::Faint,
    }
}

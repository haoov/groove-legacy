//! The MR's sidebar: its facts, then its pipeline.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::{CiState, ReviewState};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};

use crate::Ui;
use crate::ctx::Ctx;
use crate::views::session::cards;

pub fn body(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), room: &mut Rect) {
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
    linked(ctx, app, &mut side);
    for one in facts.into_iter().flatten() {
        cards::field(ctx, &mut side, one);
    }
    *room = column_in(*room, [Spec::tall(side.y - room.y), Spec::fill()])[1];
    super::pipeline::draw(ctx, (app, ui, read), room);
}

/// `MR  !44`, the number opening the MR's page, as a worktree row's does.
fn linked(ctx: &mut Ctx, app: &AppState, room: &mut Rect) {
    let held = super::held(app).and_then(|one| app.delivery.held(&one.id)?.mr.as_ref());
    let Some(mr) = held else {
        return;
    };
    let [mut line, rest] = column_in(*room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *room = rest;
    let [first, rest] = row_in(line, [Spec::wide(ctx.tokens.aside_near), Spec::fill()]);
    line = rest;
    let mut name = first;
    groove_ui_kit::widgets::cap(ctx, &mut name, "mr", Role::Ghost);
    let number = format!("{}{}", mr.forge.sigil(), mr.remote_id);
    crate::components::mr_link(ctx, line, line.x, (&number, &mr.url, Role::Accent));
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

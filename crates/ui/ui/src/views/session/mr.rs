//! The MR mode: the selected worktree's merge request on a card, then its activity.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::Rect;
use groove_types::Worktree;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::Button;

use super::cards;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Hits, Scroller, Target};
use crate::views::grid::{Kept, shown};

mod act;
pub(crate) mod activity;
pub mod aside;
pub(crate) mod drawn;
pub(crate) mod grid;
mod job;
mod pipeline;
mod state;

pub use act::MrAct;
pub use activity::Shown;
pub use state::ForgeUi;

pub(crate) const MR: &str = "mr";
pub(crate) const ACTIVITY: &str = "activity";
pub(crate) const REVIEW: &str = "review";

/// The selected worktree, while its MR is known.
pub(crate) fn held(app: &AppState) -> Option<&Worktree> {
    let worktree = app.session.selected_worktree()?;
    app.delivery.held(&worktree.id)?.mr.as_ref()?;
    Some(worktree)
}

/// Whether a reply is typed under one of the MR's threads.
pub(crate) fn replying(app: &AppState, ui: &Ui) -> bool {
    let Some(draft) = ui
        .session
        .noting
        .as_ref()
        .filter(|one| one.anchor.is_none())
    else {
        return false;
    };
    if draft.drafted.is_some() {
        return draft_of(app).is_some();
    }
    read(app).is_some_and(|read| read.threads.iter().any(|one| one.id == draft.thread))
}

/// The review the agent drafted on the selected worktree's MR.
pub(crate) fn draft_of(app: &AppState) -> Option<&groove_types::ReviewDraft> {
    let worktree = held(app)?;
    app.session.selected()?.drafts.get(&worktree.id)
}

/// Whether the review section stands: over someone else's MR, or wherever a draft is.
fn stands(app: &AppState, read: &Snapshot) -> bool {
    !read.details.mine || draft_of(app).is_some()
}

/// The selected worktree's MR as its forge last read it.
pub(crate) fn read(app: &AppState) -> Option<&Snapshot> {
    app.delivery.held(&held(app)?.id)?.read.as_ref()
}

/// The MR's rows in sight at the scroll, from the top of the pane.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    if read(app).is_none() {
        return absent(ctx, app, area);
    }
    let kept = Kept {
        laid: Hits::forge_mut,
        scroller: Scroller::Mr,
        top: ui.session.mr,
        held: ui.session.forge.held,
    };
    let grid = |cols| grid::of(app, ui, cols);
    shown(ctx, area, (grid, kept), drawn::draw);
}

/// `FIX` at the right of `room`, as the PLAN card's UPDATE stands, sending its skill.
pub(crate) fn fix(ctx: &mut Ctx, room: &mut Rect, act: MrAct) {
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    let button = Button::new("FIX", Target::MrAct(act), Role::Accent, tint).edged(edge);
    button.right(ctx, room, ctx.tokens.sm);
}

/// No MR read yet: still on its way, or none on the branch.
fn absent(ctx: &mut Ctx, app: &AppState, area: Rect) {
    if held(app).is_some() {
        let row = [Spec::tall(ctx.tokens.row), Spec::fill()];
        let [line, _] = column_in(cards::room(ctx, area), row);
        Label::new("Reading the MR…", ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
    }
    none_yet(ctx, area);
}

/// No MR on the branch: one line, and the button that asks the agent to open it.
fn none_yet(ctx: &mut Ctx, area: Rect) {
    let (row, md, sm) = (ctx.tokens.row, ctx.tokens.md, ctx.tokens.sm);
    let specs = [
        Spec::tall(row),
        Spec::tall(row + md),
        Spec::tall(sm),
        Spec::fill(),
    ];
    let [line, mut act, _, _] = column_in(cards::room(ctx, area), specs);
    Label::new("No MR on this branch yet.", ctx.styles.body(Role::Faint)).draw(ctx, line);
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    Button::new(
        "ASK THE AGENT TO OPEN IT",
        Target::MrAct(MrAct::Create),
        Role::Accent,
        tint,
    )
    .edged(edge)
    .left(ctx, &mut act, 0.0);
}

/// The open job's log, the Change view that stands while one is open.
pub fn job_pane(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let Some(read) = read(app) else {
        return absent(ctx, app, area);
    };
    let job = app.delivery.job.as_ref();
    match job.is_some_and(|one| job::holds(read, &one.id)) {
        true => job::draw(ctx, (app, ui), read, area),
        false => draw(ctx, app, ui, area),
    }
}

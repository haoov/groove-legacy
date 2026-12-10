//! The pipeline in the MR's sidebar: its row tinted in its state, then each stage folding over
//! its jobs, a failed stage open at first.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::{Edges, Rect};
use groove_types::{CiJob, CiStage, CiState, CiStatus};
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::ground;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{cap, flat_row, fold};

use super::aside::ci_role;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;

pub(super) fn draw(ctx: &mut Ctx, (app, ui, read): (&AppState, &Ui, &Snapshot), room: &mut Rect) {
    let Some(ci) = read.ci.as_ref() else {
        return;
    };
    *room = column_in(*room, [Spec::tall(ctx.tokens.md), Spec::fill()])[1];
    let [line, rest] = column_in(*room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *room = rest;
    let mut line = tinted(ctx, line, ci.state);
    if ci.state == CiState::Failed && read.details.mine {
        super::fix(ctx, &mut line, super::MrAct::FixCi);
    }
    Label::new(ci.state.label(), ctx.styles.body(ci_role(ci.state))).right(
        ctx,
        &mut line,
        ctx.tokens.sm,
    );
    cap(ctx, &mut line, &named(ci), Role::Ghost);
    let held = read_job(ui, app);
    for stage in &ci.stages {
        staged(ctx, (ui, held), room, stage);
    }
}

/// The job whose log the tab shows.
fn read_job<'a>(ui: &Ui, app: &'a AppState) -> Option<&'a str> {
    let job = app
        .delivery
        .job
        .as_ref()
        .filter(|_| ui.session.shows(crate::views::session::View::Job))?;
    Some(job.id.as_str())
}

/// Whether the stage stands open: a failed one until folded, any other once opened.
pub(crate) fn open(ui: &Ui, stage: &CiStage) -> bool {
    let flipped = ui.session.stages.contains(&stage.name);
    (stage.state == CiState::Failed) != flipped
}

/// One stage's row, folding, and its jobs under it while open.
fn staged(ctx: &mut Ctx, (ui, held): (&Ui, Option<&str>), room: &mut Rect, stage: &CiStage) {
    let shown = open(ui, stage);
    let [line, rest] = column_in(*room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *room = rest;
    let target = Target::StageFold(stage.name.clone());
    let inner = tinted(ctx, line, stage.state);
    flat_row(ctx, line, target, false);
    let mut line = inner;
    fold(ctx, &mut line, shown, Role::Faint);
    stated(ctx, &mut line, stage.state);
    Label::new(&stage.name, ctx.styles.body(Role::Text)).draw(ctx, line);
    if !shown {
        return;
    }
    for job in &stage.jobs {
        jobbed(ctx, room, (job, held == Some(job.id.as_str())));
    }
}

/// One job, indented under its stage, its state at the right; a click opens its log.
fn jobbed(ctx: &mut Ctx, room: &mut Rect, (job, held): (&CiJob, bool)) {
    let [row, rest] = column_in(*room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    *room = rest;
    let open = Target::MrAct(super::MrAct::OpenJob(job.id.clone(), job.name.clone()));
    let tint = matches!(job.state, CiState::Failed | CiState::Running);
    let mut line = match tint {
        true => tinted(ctx, row, job.state),
        false => row.pad(Edges::across(ctx.tokens.md, ctx.tokens.md)),
    };
    flat_row(ctx, row, open, held);
    line = line.pad(Edges {
        left: ctx.tokens.xl,
        ..Edges::all(0.0)
    });
    stated(ctx, &mut line, job.state);
    let role = if held { Role::Text } else { Role::Faint };
    Label::new(&job.name, ctx.styles.body(role)).draw(ctx, line);
}

/// The row's ground in its state's tint, none for a quiet state; returns its padded room.
fn tinted(ctx: &mut Ctx, line: Rect, state: CiState) -> Rect {
    let role = ci_role(state);
    if role != Role::Faint {
        ground(ctx, line, Ground::RowTint(role));
    }
    line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md))
}

fn stated(ctx: &mut Ctx, line: &mut Rect, state: CiState) {
    Label::new(state.label(), ctx.styles.body(ci_role(state))).right(ctx, line, ctx.tokens.sm);
}

/// `pipeline · #8812` where its page ends on its number.
fn named(ci: &CiStatus) -> String {
    let last = ci
        .url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    match !last.is_empty() && last.chars().all(|c| c.is_ascii_digit()) {
        true => format!("pipeline · #{last}"),
        false => "pipeline".to_string(),
    }
}

//! A pipeline job's log in the MR tab: a band naming the job, then its lines in the editor, as a
//! pod's log reads.

use groove_controllers::AppState;
use groove_controllers::delivery_service::{JobLog, Snapshot};
use groove_gfx::{Edges, Rect};
use groove_types::{CiJob, CiState};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::hairline;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, Side, Tab, tab_group};

use super::MrAct;
use super::aside::ci_role;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;

/// The job's log in place of the MR, while one is open.
pub(super) fn draw(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), read: &Snapshot, area: Rect) {
    let Some(log) = app.delivery.job.as_ref() else {
        return;
    };
    let tall = Spec::default().height(ctx.tokens.bar);
    let [band, body] = column_in(area, [tall, Spec::fill()]);
    banded(ctx, band, (log, read));
    let mut body = body.pad(Edges::all(ctx.tokens.sm));
    sections(ctx, &mut body, log);
    crate::views::session::diff::finder::above(ctx, &mut body, ui);
    match (&log.buffer, &log.failed) {
        (Some(_), _) => crate::views::session::diff::editor(ctx, app, ui, body),
        (None, Some(failed)) => said(ctx, body, failed, Role::Bad),
        (None, None) => said(ctx, body, "Reading the log…", Role::Faint),
    }
}

/// `ALL`, then a tab a section, while the log has sections.
fn sections(ctx: &mut Ctx, body: &mut Rect, log: &JobLog) {
    if log.sections.is_empty() {
        return;
    }
    let (row, sm) = (ctx.tokens.row, ctx.tokens.sm);
    let [mut line, _, rest] = column_in(*body, [Spec::tall(row), Spec::tall(sm), Spec::fill()]);
    *body = rest;
    let named: Vec<String> = log
        .sections
        .iter()
        .map(|(name, _)| name.to_uppercase())
        .collect();
    let all = std::iter::once(("ALL", None));
    let each = named
        .iter()
        .enumerate()
        .map(|(at, name)| (name.as_str(), Some(at)));
    let tabs = all
        .chain(each)
        .map(|(label, one)| {
            Tab::new(
                label,
                Target::MrAct(MrAct::JobSection(one)),
                one == log.shown,
            )
        })
        .collect();
    tab_group(ctx, &mut line, tabs, (Side::Left, 0.0));
}

/// `← MR`, the job, its stage and state, and `FIX` while it failed on one's own MR.
fn banded(ctx: &mut Ctx, band: Rect, (log, read): (&JobLog, &Snapshot)) {
    hairline(ctx, band, ctx.styles.line());
    let mut room = band.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let hover = ctx.styles.glass_hover();
    let back = Target::MrAct(MrAct::CloseJob);
    Button::new("← MR", back, Role::Muted, hover)
        .flat()
        .hover(hover)
        .left(ctx, &mut room, ctx.tokens.md);
    let found = of(read, &log.id);
    if let Some((_, job)) = found {
        if read.details.mine && job.state == CiState::Failed {
            super::fix(ctx, &mut room, MrAct::FixCi);
        }
        let style = ctx.styles.body(ci_role(job.state));
        Label::new(job.state.label(), style).right(ctx, &mut room, ctx.tokens.md);
    }
    Label::new(&log.name, ctx.styles.label(Role::Text)).left(ctx, &mut room, ctx.tokens.md);
    if let Some((stage, _)) = found {
        let at = format!("{stage} · !{}", read.number);
        Label::new(&at, ctx.styles.small(Role::Ghost)).draw(ctx, room);
    }
}

/// Whether the job is one of this MR's pipeline.
pub(super) fn holds(read: &Snapshot, id: &str) -> bool {
    of(read, id).is_some()
}

/// The job by its id, with the name of the stage it runs in.
fn of<'a>(read: &'a Snapshot, id: &str) -> Option<(&'a str, &'a CiJob)> {
    let stages = read.ci.as_ref()?.stages.iter();
    stages
        .flat_map(|stage| stage.jobs.iter().map(move |job| (stage.name.as_str(), job)))
        .find(|(_, job)| job.id == id)
}

fn said(ctx: &mut Ctx, body: Rect, text: &str, role: Role) {
    let line = body.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let [line, _] = column_in(line, [Spec::default().height(ctx.tokens.row), Spec::fill()]);
    Label::new(text, ctx.styles.body(role)).draw(ctx, line);
}

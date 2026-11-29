//! What Groove did and heard for the opened sessions, as a log: newest first, quiet.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::TimelineKind;

mod line;
mod runs;
pub(crate) mod tip;

use runs::{Item, Run};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Scroller;
use crate::offsets::listed;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;

/// The lines in the panel's room under its head.
pub fn draw(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) {
    lines(ctx, body.pad(Edges::xy(0.0, ctx.tokens.xs)), app, ui);
}

/// The lines, scrolled and clipped to the room they have.
fn lines(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) {
    let shown = shown(app, ui);
    if shown.is_empty() {
        let style = ctx.styles.small(Role::Ghost);
        let room = body.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        let [line, _] = column_in(
            room,
            [Spec::default().height(ctx.tokens.line), Spec::fill()],
        );
        Label::new("nothing yet", style).draw(ctx, line);
        return;
    }
    let tall = ctx.tokens.feed_row;
    let open = ui.rail.open;
    let at = (Scroller::Feed, ui.offset(Scroller::Feed));
    listed(
        ctx,
        body,
        at,
        &shown,
        |_| tall,
        |ctx, line, one| line::draw(ctx, line, one, (app, open)),
    );
}

/// One line of the feed: a job running now, a run of what happened, or one of an open run, the last of it marked.
enum Line<'a> {
    Job(&'a str),
    Run(Run<'a>),
    Under(Item<'a>, bool),
}

/// The running jobs first, then what happened, newest first, each run folded unless open.
fn shown<'a>(app: &'a AppState, ui: &Ui) -> Vec<Line<'a>> {
    let mut out: Vec<Line<'a>> = app
        .pending
        .iter()
        .rev()
        .map(|job| Line::Job(&job.label))
        .collect();
    let mut over = happened(app);
    over.sort_by_key(|one| std::cmp::Reverse(one.at().seconds()));
    for run in runs::folded(over) {
        let opened = run.items.len() > 1 && ui.rail.open == Some(run.key());
        let under: Vec<Item<'a>> = match opened {
            true => run.items.clone(),
            false => Vec::new(),
        };
        out.push(Line::Run(run));
        let last = under.len().saturating_sub(1);
        let lines = under.into_iter().enumerate();
        out.extend(lines.map(|(at, one)| Line::Under(one, at == last)));
    }
    out
}

/// What is over: every session's events but the agent's turns, and Groove's own errors and notes.
fn happened(app: &AppState) -> Vec<Item<'_>> {
    let mut out: Vec<Item<'_>> = app
        .session
        .feed
        .iter()
        .filter(|one| !matches!(one.kind, TimelineKind::TurnStart | TimelineKind::TurnEnd))
        .map(Item::Event)
        .collect();
    out.extend(app.errors.iter().map(Item::Bad));
    out.extend(app.notes.iter().map(Item::Said));
    out
}

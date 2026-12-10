//! One line of the feed's log: how long ago, a short code for its kind, then what happened.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::{SessionId, TimelineKind, Timestamp};

use super::super::RunKey;
use super::Line;
use super::runs::{Item, Run};
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::{flat_ground, flat_row};

/// What a line writes in its three columns, and the colour of its code and its text.
pub(super) struct Logged {
    pub age: String,
    pub code: &'static str,
    pub text: String,
    pub role: Role,
}

/// One line of the feed, drawn in the row the list gives it; `every` names each event's session.
pub(super) fn draw(
    ctx: &mut Ctx,
    line: Rect,
    one: &Line<'_>,
    (app, open): (&AppState, Option<RunKey>),
) {
    match one {
        Line::Job(label) => {
            let job = Logged {
                age: "··".into(),
                code: "job",
                text: label.to_string(),
                role: Role::Working,
            };
            logged(ctx, line, &job);
        }
        Line::Run(run) => folded(ctx, line, run, (app, open)),
        Line::Under(item, last) => {
            let target = reachable(ctx, line, *item);
            let mut said = said(app, *item, (false, ctx.now));
            said.code = if *last { "└" } else { "│" };
            logged(ctx, line, &said);
            super::tip::offer(ctx, line, &target, (app, *item));
        }
    }
}

/// A run's line: one event as it is, or several as one with their count, open or shut.
fn folded(ctx: &mut Ctx, line: Rect, run: &Run<'_>, (app, open): (&AppState, Option<RunKey>)) {
    let newest = run.items[0];
    if let Item::Bad(_) = newest {
        flat_ground(ctx, line, ctx.styles.row_tint(Role::Bad));
    }
    let mut said = said(app, newest, (true, ctx.now));
    let count = run.items.len();
    let target = if count > 1 {
        let key = run.key();
        let shown = open == Some(key);
        flat_row(ctx, line, Target::FeedRun(key), shown);
        let turn = if shown { '▾' } else { '▸' };
        said.text = format!("{} ×{count} {turn}", act(newest));
        Target::FeedRun(key)
    } else {
        reachable(ctx, line, newest)
    };
    logged(ctx, line, &said);
    super::tip::offer(ctx, line, &target, (app, newest));
}

/// The three columns: the age and the code each as wide as their longest, the text in the rest.
fn logged(ctx: &mut Ctx, line: Rect, said: &Logged) {
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut room = line.pad(Edges::across(md, md));
    let ghost = ctx.styles.log(Role::Ghost);
    let age_wide = ctx.measure("00m", &ghost);
    let [age, _, rest] = row_in(room, [Spec::wide(age_wide), Spec::wide(sm), Spec::fill()]);
    room = rest;
    Label::new(&said.age, ghost).draw(ctx, age);
    let code_role = match said.role {
        Role::Text => Role::Faint,
        other => other,
    };
    let code_style = ctx.styles.log(code_role);
    let code_wide = ctx.measure("note", &code_style);
    let [code, _, rest] = row_in(room, [Spec::wide(code_wide), Spec::wide(sm), Spec::fill()]);
    room = rest;
    Label::new(said.code, code_style).draw(ctx, code);
    Label::new(&said.text, ctx.styles.log(said.role)).draw(ctx, room);
}

/// What one item writes, its session named when `every`, its age at `now`.
pub(super) fn said(app: &AppState, item: Item<'_>, (every, now): (bool, Timestamp)) -> Logged {
    let age = ago(item.at().age_at(now));
    match item {
        Item::Bad(bad) => Logged {
            age,
            code: "err",
            text: bad.what.message.clone(),
            role: Role::Bad,
        },
        Item::Said(said) => Logged {
            age,
            code: "note",
            text: said.what.clone(),
            role: Role::Text,
        },
        Item::Event(event) => {
            let title = every.then(|| named(app, &event.session));
            let what = match event.subject.is_empty() {
                true => act(item).to_string(),
                false => format!("{} {}", act(item), event.subject),
            };
            Logged {
                age,
                code: code_of(event.kind),
                text: match title {
                    Some(title) => format!("{title} \u{b7} {what}"),
                    None => what,
                },
                role: Role::Text,
            }
        }
    }
}

/// What an item did, as a word or two.
pub(super) fn act(item: Item<'_>) -> &'static str {
    match item {
        Item::Bad(_) => "error",
        Item::Said(_) => "note",
        Item::Event(event) => match event.kind {
            TimelineKind::TurnStart | TimelineKind::TurnEnd => "turn",
            kind => kind.label(),
        },
    }
}

/// The short code of a kind of event, four letters at most.
fn code_of(kind: TimelineKind) -> &'static str {
    match kind {
        TimelineKind::TurnStart | TimelineKind::TurnEnd => "agt",
        TimelineKind::Commit
        | TimelineKind::Push
        | TimelineKind::Pull
        | TimelineKind::Rebase
        | TimelineKind::RepoAdded
        | TimelineKind::WorktreeAdded
        | TimelineKind::WorktreeRemoved => "git",
        TimelineKind::MrOpened
        | TimelineKind::MrUpdated
        | TimelineKind::MrMerged
        | TimelineKind::MrClosed => "mr",
        TimelineKind::Review | TimelineKind::Note => "note",
        TimelineKind::ClusterRead | TimelineKind::ClusterWrite => "kube",
    }
}

/// The session's number as its row shows it, else its id.
fn named(app: &AppState, session: &SessionId) -> String {
    let open = app
        .session
        .open
        .iter()
        .find(|one| &one.session.id == session);
    let number = open.and_then(|one| super::super::kind::number(app, one));
    number.unwrap_or_else(|| session.to_string())
}

/// The line lit under the pointer, a click taking it to its session when it has one.
fn reachable(ctx: &mut Ctx, line: Rect, item: Item<'_>) -> Target {
    let target = Target::FeedLine(item.session().cloned(), item.at());
    flat_row(ctx, line, target.clone(), false);
    target
}

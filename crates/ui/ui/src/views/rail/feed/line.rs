//! One line of the feed's log: how long ago, a short code for its kind, then what happened.

use groove_controllers::AppState;
use groove_types::{SessionId, TimelineKind, Timestamp};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::ago;

use super::runs::{Item, Run};
use crate::hit::Target;
use crate::views::grid::{Ground, Row, Since, Span, width};

/// What a line writes in its three columns, and the colour of its code and its text.
pub(super) struct Logged {
    pub code: &'static str,
    pub text: String,
    pub role: Role,
}

/// The cells the age takes, then the code.
const AGE: usize = 3;
const CODE: usize = 4;

/// A job running now.
pub(super) fn job(label: &str) -> Row<'static> {
    let job = Logged {
        code: "job",
        text: label.to_string(),
        role: Role::Working,
    };
    let age = vec![Span::thin("··", Role::Ghost), Span::gap(AGE - 2)];
    Row::of(logged(age, &job))
}

/// One event, a click taking the user to its session.
pub(super) fn item(app: &AppState, item: Item<'_>) -> Row<'static> {
    let mut row = Row::of(logged(aged(item), &said(app, item, true)));
    row.target = Some(reached(item));
    if let Item::Bad(_) = item {
        row.ground = Ground::Tint(Role::Bad);
    }
    row
}

/// The row that folds a run: what it did and how many times, its fold's mark after.
pub(super) fn head(app: &AppState, run: &Run<'_>, open: bool) -> Row<'static> {
    let newest = run.items[0];
    let mut said = said(app, newest, true);
    said.text = format!("{} \u{d7}{}", act(newest), run.items.len());
    let mut spans = logged(aged(newest), &said);
    spans.extend([Span::gap(1), Span::folded(open, Role::Faint)]);
    let mut row = Row::of(spans);
    if let Item::Bad(_) = newest {
        row.ground = Ground::Tint(Role::Bad);
    }
    row
}

/// One line of an open run, hung on its tree.
pub(super) fn under(app: &AppState, item: Item<'_>, last: bool) -> Row<'static> {
    let mut said = said(app, item, false);
    said.code = if last { "└" } else { "│" };
    let mut row = Row::of(logged(aged(item), &said));
    row.target = Some(reached(item));
    row
}

fn aged(item: Item<'_>) -> Vec<Span<'static>> {
    vec![Span::since_in(Since::Ago(item.at()), Role::Ghost, AGE)]
}

/// The three columns: the age and the code each as wide as their longest, the text in the rest.
fn logged(age: Vec<Span<'static>>, said: &Logged) -> Vec<Span<'static>> {
    let code_role = match said.role {
        Role::Text => Role::Faint,
        other => other,
    };
    let rest = CODE + 1 - width(said.code).min(CODE);
    let mut out = vec![Span::gap(1)];
    out.extend(age);
    out.extend([
        Span::gap(1),
        Span::thin(said.code, code_role),
        Span::gap(rest),
    ]);
    out.push(Span::thin(said.text.clone(), said.role));
    out
}

/// What one item writes, its session named when `every`.
pub(super) fn said(app: &AppState, item: Item<'_>, every: bool) -> Logged {
    match item {
        Item::Bad(bad) => Logged {
            code: "err",
            text: bad.what.message.clone(),
            role: Role::Bad,
        },
        Item::Said(said) => Logged {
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

/// How long ago `item` happened, as a line writes it at `now`.
pub(super) fn age(item: Item<'_>, now: Timestamp) -> String {
    ago(item.at().age_at(now))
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
    let open = app.session.opens().find(|one| &one.session.id == session);
    let number = open.and_then(|one| super::super::kind::number(app, one));
    number.unwrap_or_else(|| session.to_string())
}

/// Where a click on the line takes the user: its session when it has one.
fn reached(item: Item<'_>) -> Target {
    Target::FeedLine(item.session().cloned(), item.at())
}

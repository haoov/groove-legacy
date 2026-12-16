//! The rows that open something in the gutter: an item's head, a reply's, a finding's, a commit.

use groove_types::{Finding, MrNote, Timestamp};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::ago;

use super::{INSET, Owner, WORDS, acts, lead};
use crate::hit::Target;
use crate::views::grid::{Row, Span};
use crate::views::session::mr::activity::head::Head;

/// `■ who did what on what`, when at the end, faded once resolved.
pub(super) fn head<'a>(head: Head, (at, now): (Timestamp, Timestamp)) -> Row<'a> {
    let fade = |role| if head.dim { Role::Ghost } else { role };
    let mut row = Row::blank();
    row.to(INSET).push(Span::icon(Mark::Item, head.role));
    row.to(WORDS)
        .push(Span::named(head.who, fade(Role::Text)))
        .push(Span::gap(1))
        .push(Span::thin(head.verb, fade(Role::Faint)));
    if let Some(target) = head.target {
        row.push(Span::gap(1))
            .push(Span::thin(target, fade(Role::Accent)));
    }
    row.end = vec![Span::thin(ago(at.age_at(now)), Role::Ghost)];
    row
}

/// `└ who replied · when`, then `e edit  d delete` on the user's own.
pub(super) fn replied<'a>(note: &'a MrNote, owner: Owner<'a>, now: Timestamp) -> Row<'a> {
    let mut row = lead(true);
    let when = format!("replied · {}", ago(note.created_at.age_at(now)));
    row.to(WORDS)
        .push(Span::sign("└", Role::Ghost))
        .push(Span::gap(1))
        .push(Span::named(note.author.as_str(), Role::Text))
        .push(Span::gap(1))
        .push(Span::thin(when, Role::Ghost));
    if let Owner::Thread(thread, at) = owner {
        let own = super::owned(thread, at);
        if !own.is_empty() {
            row.push(Span::gap(2));
            row.spans.extend(acts::shown(own));
        }
    }
    row
}

/// `■ issue (blocking)  values.yaml:12`: its label in its colour, the line it is about.
pub(super) fn finding<'a>(one: &'a Finding) -> Row<'a> {
    let labelled = groove_types::labelled(&one.body);
    let role = labelled.as_ref().map_or(Role::Faint, |said| {
        crate::components::label_role(said.label)
    });
    let mut row = Row::blank();
    row.to(INSET).push(Span::icon(Mark::Item, role));
    row.to(WORDS);
    if let Some(said) = labelled {
        let label = groove_types::Labelled::prefix(said.label, &said.decorations);
        let label = label.trim_end().trim_end_matches(':').to_string();
        row.push(Span::named(label, role)).push(Span::gap(2));
    }
    row.push(Span::thin(
        format!("{}:{}", one.path, one.line),
        Role::Accent,
    ));
    row
}

/// `1a2b3c4  feat: read the checks`, a click that opens the change.
pub(super) fn commit<'a>(sha: &'a str, subject: &'a str) -> Row<'a> {
    let mut row = lead(true);
    row.to(WORDS)
        .push(Span::thin(sha, Role::Ghost))
        .push(Span::gap(2))
        .push(Span::thin(subject, Role::Text));
    row.target = Some(Target::Commit(sha.to_string()));
    row
}

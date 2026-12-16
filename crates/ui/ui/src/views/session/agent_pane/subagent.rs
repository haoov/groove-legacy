//! An agent the agent sent: its type, task, state and time; opened, its steps and its answer.

use groove_types::Timestamp;
use groove_types::chat::{Chat, Entry, Sent, Subagent};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::lasted;

use super::grid::{GUTTER, Out, wrap};
use super::parts::{after, marked, tally};
use crate::hit::Target;
use crate::views::grid::{Row, Span};

/// Its head row; opened, its steps counted and its whole answer under it.
pub(super) fn rows<'a>(out: &mut Out<'a, '_>, sub: &'a Subagent) {
    let open = out.seen.opened.contains(&sub.id);
    out.push(head(sub, open, out.seen.now));
    if !open {
        return;
    }
    if !sub.steps.steps.is_empty() {
        let mut row = after();
        row.spans.extend(tally(&sub.steps));
        out.push(row);
    }
    let answer = sub.answer.as_deref().unwrap_or_default();
    for piece in wrap(answer, out.seen.cols - GUTTER) {
        let mut row = after();
        row.push(Span::thin(piece, Role::Muted));
        out.push(row);
    }
}

/// `▸ ◆ explore · its task` at the left; its state and how long it took at the end.
fn head<'a>(sub: &'a Subagent, open: bool, now: Timestamp) -> Row<'a> {
    let mut row = marked(Span::folded(open, Role::Ghost));
    row.push(Span::icon(Mark::Sent, Role::Hue(groove_types::Hue::Mauve)))
        .push(Span::gap(1))
        .push(Span::thin(sub.kind.as_str(), Role::Muted))
        .push(Span::gap(1))
        .push(Span::thin(format!("· {}", sub.task), Role::Faint));
    let (word, role) = state(sub.state);
    row.end = vec![Span::thin(word, role)];
    if let Some(took) = took(now, sub) {
        row.end
            .extend([Span::gap(1), Span::thin(took, Role::Ghost)]);
    }
    row.target = Some(Target::Commands(sub.id.clone()));
    row
}

/// How it stands, in a word and its colour.
pub(super) fn state(sent: Sent) -> (&'static str, Role) {
    match sent {
        Sent::Working => ("working", Role::Accent),
        Sent::Done => ("done", Role::Ok),
        Sent::Failed => ("failed", Role::Bad),
        Sent::Stopped => ("stopped", Role::Warn),
    }
}

/// How long it worked: to its answer, or to now while it works.
fn took(now: Timestamp, sub: &Subagent) -> Option<String> {
    let since = sub.since?;
    let until = match sub.state {
        Sent::Working => now,
        _ => sub.until?,
    };
    let took = since.age_at(until);
    (!took.is_zero()).then(|| lasted(took))
}

/// The agents the dock follows: every one still working, and those done since the user last spoke.
pub(super) fn docked(chat: Option<&Chat>) -> Vec<&Subagent> {
    let entries = chat.map_or(&[][..], Chat::entries);
    let spoke = entries.iter().rposition(|one| matches!(one, Entry::You(_)));
    let since = spoke.map_or(0, |at| at + 1);
    let sent = entries
        .iter()
        .enumerate()
        .filter_map(|(at, one)| match one {
            Entry::Subagent(sub) => Some((at, sub)),
            _ => None,
        });
    let shown = sent.filter(|(at, sub)| sub.state == Sent::Working || *at >= since);
    shown.map(|(_, sub)| sub).collect()
}

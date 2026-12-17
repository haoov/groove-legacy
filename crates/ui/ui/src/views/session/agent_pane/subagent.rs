//! An agent the agent sent: its type, task, state and time; opened, its steps and its answer.

use groove_types::chat::{Chat, Entry, Sent, Subagent};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::lasted;

use super::grid::{GUTTER, Out, wrap};
use super::parts::{after, tally};
use crate::hit::Target;
use crate::views::grid::{Fold, Look, Row, Since, Span};

/// Its head row; opened, its steps counted and its whole answer under it.
pub(super) fn rows<'a>(out: &mut Out<'a, '_>, sub: &'a Subagent) {
    let open = out.seen.opened.contains(&sub.id);
    out.push(head(sub, open));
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
fn head<'a>(sub: &'a Subagent, open: bool) -> Row<'a> {
    let said = vec![
        Span::icon(Mark::Sent, Role::Hue(groove_types::Hue::Mauve)),
        Span::gap(1),
        Span::thin(sub.kind.as_str(), Role::Muted),
        Span::gap(1),
        Span::thin(format!("· {}", sub.task), Role::Faint),
    ];
    let target = Target::Commands(sub.id.clone());
    let mut fold = Fold::new(Look::Node(0, Role::Ghost), said, (target, open));
    let (word, role) = state(sub.state);
    fold.end = vec![Span::thin(word, role)];
    if let Some(took) = took(sub) {
        fold.end.extend([Span::gap(1), took]);
    }
    fold.head(0)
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
fn took<'a>(sub: &Subagent) -> Option<Span<'a>> {
    let since = sub.since?;
    if sub.state == Sent::Working {
        return Some(Span::since(Since::Lasted(since), Role::Ghost));
    }
    let took = since.age_at(sub.until?);
    (!took.is_zero()).then(|| Span::thin(lasted(took), Role::Ghost))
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

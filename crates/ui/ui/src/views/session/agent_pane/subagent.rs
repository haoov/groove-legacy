//! An agent the agent sent: its type, task, state and time; opened, its steps and its answer.

use groove_gfx::Rect;
use groove_types::chat::{Chat, Entry, Sent, Subagent};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::{Label, lasted};
use groove_ui_kit::widgets::glass_hoverable;

use super::grid::{GUTTER, Line, Seen, wrap};
use super::parts::{after, cell, cut, gutter, read, tally};
use crate::ctx::Ctx;
use crate::hit::Target;

/// Its head row; opened, its steps counted and its whole answer under it.
pub(super) fn lines<'a>(sub: &'a Subagent, seen: &Seen) -> Vec<Line<'a>> {
    let open = seen.opened.contains(&sub.id);
    let mut out = vec![Line::Sent(sub, open)];
    if !open {
        return out;
    }
    if !sub.steps.steps.is_empty() {
        out.push(Line::Tally(&sub.steps));
    }
    let answer = sub.answer.as_deref().unwrap_or_default();
    out.extend(
        wrap(answer, seen.cols - GUTTER)
            .into_iter()
            .map(Line::Answer),
    );
    out
}

/// `▸ ◆ explore · its task` at the left; its state and how long it took at the right.
pub(super) fn head(ctx: &mut Ctx, line: Rect, sub: &Subagent, open: bool) {
    glass_hoverable(ctx, line, Target::Commands(sub.id.clone()));
    let mark = if open { "▾" } else { "▸" };
    let mut top = gutter(ctx, line, mark, Role::Ghost);
    let gap = cell(ctx);
    if let Some(took) = took(ctx, sub) {
        Label::new(&took, ctx.styles.body(Role::Ghost)).right(ctx, &mut top, 0.0);
    }
    let (word, role) = state(sub.state);
    Label::new(word, ctx.styles.body(role)).right(ctx, &mut top, gap);
    let mark = ctx.styles.body(Role::Hue(groove_types::Hue::Mauve));
    Label::new("◆", mark).left(ctx, &mut top, gap);
    Label::new(&sub.kind, ctx.styles.body(Role::Muted)).left(ctx, &mut top, gap);
    cut(ctx, top, &format!("· {}", sub.task), Role::Faint);
}

/// Its steps counted, under its head.
pub(super) fn tallied(ctx: &mut Ctx, line: Rect, steps: &groove_types::chat::Glance) {
    let mut room = after(ctx, line, GUTTER);
    tally(ctx, &mut room, steps);
}

pub(super) fn answer(ctx: &mut Ctx, line: Rect, text: &str) {
    let room = after(ctx, line, GUTTER);
    read(ctx, room, text, Role::Muted);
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
pub(super) fn took(ctx: &Ctx, sub: &Subagent) -> Option<String> {
    let since = sub.since?;
    let until = match sub.state {
        Sent::Working => ctx.now,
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

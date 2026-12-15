//! A command the agent proposed: its line and why, then `r run · e edit · d drop`, or what became of it.

use groove_gfx::Rect;
use groove_types::chat::Proposed;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::glass_hoverable;

use super::grid::{GUTTER, Line, Part, Seen, wrap};
use super::parts::{after, cell, cut, gutter, tinted};
use crate::ctx::Ctx;
use crate::hit::Target;

/// What a card does to the proposal its tool call names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposedAct {
    Run,
    Edit,
    Drop,
}

/// What became of the proposals, by their tool call.
#[derive(Clone, Copy)]
pub(crate) struct Decided<'a> {
    pub typed: &'a [String],
    pub dropped: &'a [String],
}

/// What became of a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stands {
    Waiting,
    Typed,
    Dropped,
}

impl Decided<'_> {
    pub(crate) fn of(&self, one: &Proposed) -> Stands {
        match (self.typed.contains(&one.id), self.dropped.contains(&one.id)) {
            (true, _) => Stands::Typed,
            (_, true) => Stands::Dropped,
            _ => Stands::Waiting,
        }
    }
}

/// Its head, its line and its reason wrapped, then its acts.
pub(super) fn lines<'a>(one: &'a Proposed, seen: &Seen) -> Vec<Line<'a>> {
    let stands = seen.decided.of(one);
    let cols = seen.cols - GUTTER;
    let typed = wrap(&format!(">> {}", one.line), cols)
        .into_iter()
        .map(Part::Line);
    let reason = wrap(one.reason.as_deref().unwrap_or_default(), cols);
    let parts = std::iter::once(Part::Head)
        .chain(typed)
        .chain(reason.into_iter().map(Part::Reason))
        .chain(std::iter::once(Part::Acts));
    parts
        .map(|part| Line::Proposal(one, stands, part))
        .collect()
}

/// One row of the card, tinted while it waits on the user.
pub(super) fn draw(ctx: &mut Ctx, line: Rect, (one, stands): (&Proposed, Stands), part: &Part) {
    let role = match stands {
        Stands::Waiting => Role::Accent,
        _ => Role::Ghost,
    };
    if stands == Stands::Waiting {
        tinted(ctx, line, Role::Accent);
    }
    let room = after(ctx, line, GUTTER);
    match part {
        Part::Head => {
            gutter(ctx, line, "»", role);
            cut(ctx, room, "proposed command", role);
        }
        Part::Line(text) => cut(ctx, room, text, Role::Text),
        Part::Reason(text) => cut(ctx, room, text, Role::Muted),
        Part::Acts => acts(ctx, room, (&one.id, stands)),
    }
}

/// `r run  e edit  d drop` while it waits, each a click; once decided, what became of it.
fn acts(ctx: &mut Ctx, room: Rect, (id, stands): (&str, Stands)) {
    let (word, role) = match stands {
        Stands::Typed => ("typed in the terminal", Role::Ok),
        Stands::Dropped => ("dropped", Role::Ghost),
        Stands::Waiting => ("", Role::Text),
    };
    if !word.is_empty() {
        return cut(ctx, room, word, role);
    }
    let acts = [
        ("r", "run", ProposedAct::Run),
        ("e", "edit", ProposedAct::Edit),
        ("d", "drop", ProposedAct::Drop),
    ];
    let wide = |key: &str, word: &str| (key.len() + 1 + word.len() + GUTTER) as f32;
    let specs = acts.map(|(key, word, _)| Spec::wide(wide(key, word) * cell(ctx)));
    let slots: [Rect; 3] = row_in(room, specs);
    let gap = cell(ctx);
    for ((key, word, act), slot) in acts.into_iter().zip(slots) {
        glass_hoverable(ctx, slot, Target::Proposed(id.to_string(), act));
        let mut at = slot;
        Label::new(key, ctx.styles.label(Role::Accent)).left(ctx, &mut at, gap);
        Label::new(word, ctx.styles.body(Role::Muted)).draw(ctx, at);
    }
}

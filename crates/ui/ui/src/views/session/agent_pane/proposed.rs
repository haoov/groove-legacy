//! A command the agent proposed: its line and why, then `r run · e edit · d drop`, or what became of it.

use groove_types::chat::Proposed;
use groove_ui_kit::base::style::Role;

use super::grid::{GUTTER, Out, wrap};
use super::parts::{after, marked};
use crate::hit::Target;
use crate::views::grid::{Ground, Row, Span, rule};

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

/// Its head, its line and its reason wrapped, then its keys; tinted while it waits.
pub(super) fn rows<'a>(out: &mut Out<'a, '_>, one: &'a Proposed) {
    let stands = out.seen.decided.of(one);
    let role = match stands {
        Stands::Waiting => Role::Accent,
        _ => Role::Ghost,
    };
    let cols = out.seen.cols - GUTTER;
    let mut rows = vec![marked(Span::sign("»", role))];
    rows[0].push(Span::thin("proposed command", role));
    let typed = wrap(&format!(">> {}", one.line), cols).into_iter();
    let reason = wrap(one.reason.as_deref().unwrap_or_default(), cols).into_iter();
    let worded = typed.map(|one| (one, Role::Text));
    for (text, role) in worded.chain(reason.map(|one| (one, Role::Muted))) {
        let mut row = after();
        row.push(Span::thin(text, role));
        rows.push(row);
    }
    rows.push(acts(&one.id, stands));
    let keyed = KEYS.map(|(key, _, act)| (key, Target::Proposed(one.id.clone(), act)));
    for mut row in rows {
        row.acts = keyed.to_vec();
        if stands == Stands::Waiting {
            row.ground = Ground::Tint(Role::Accent);
        }
        out.push(row);
    }
}

const KEYS: [(char, &str, ProposedAct); 3] = [
    ('r', "run", ProposedAct::Run),
    ('e', "edit", ProposedAct::Edit),
    ('d', "drop", ProposedAct::Drop),
];

/// `r run  e edit  d drop` while it waits, each a click; once decided, what became of it.
fn acts<'a>(id: &str, stands: Stands) -> Row<'a> {
    let mut row = after();
    match stands {
        Stands::Typed => _ = row.push(Span::thin("typed in the terminal", Role::Ok)),
        Stands::Dropped => _ = row.push(Span::thin("dropped", Role::Ghost)),
        Stands::Waiting => {
            let keys =
                KEYS.map(|(key, word, act)| (key, word, Target::Proposed(id.to_string(), act)));
            row.spans.extend(rule::keys(keys));
        }
    }
    row
}

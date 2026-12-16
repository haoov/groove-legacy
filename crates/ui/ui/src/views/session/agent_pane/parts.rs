//! What the conversation's rows share: a gutter mark, a turn's rule, the steps' tally, the counts.

use groove_types::Timestamp;
use groove_types::chat::{Glance, Kind};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::ago;

use super::grid::GUTTER;
use crate::views::grid::{Row, Span};

/// A row with `mark` in the gutter, its words to follow from the gutter's end.
pub(super) fn marked(mark: Span) -> Row {
    let mut row = Row::of(vec![mark]);
    row.to(GUTTER);
    row
}

/// A row from the gutter's end.
pub(super) fn after<'a>() -> Row<'a> {
    let mut row = Row::blank();
    row.to(GUTTER);
    row
}

/// `── you · 4m ──────`: who opens the turn and when, the rule running to the column's end.
pub(super) fn rule<'a>(
    (agent, at, waits): (bool, Option<Timestamp>, bool),
    (cols, now): (usize, Timestamp),
) -> Row<'a> {
    let (name, role) = if agent {
        ("agent", Role::Accent)
    } else {
        ("you", Role::Ghost)
    };
    let when = match (waits, at) {
        (true, _) => " · waits".to_string(),
        (_, Some(at)) => format!(" · {}", ago(at.age_at(now))),
        _ => String::new(),
    };
    let mut row = Row::of(vec![
        Span::sign("── ", role),
        Span::named(name, role),
        Span::thin(when, role),
        Span::gap(1),
    ]);
    let dashes = cols.saturating_sub(row.width());
    row.push(Span::sign("─".repeat(dashes), role));
    row
}

/// `read 3 · searched 2 · ran 1`: each kind of step that happened, its word then its count.
pub(super) fn tally<'a>(glance: &Glance) -> Vec<Span<'a>> {
    let counted = Kind::ALL.map(|kind| (kind, glance.count(kind)));
    let shown = counted.into_iter().filter(|(_, count)| *count > 0);
    let mut out = Vec::new();
    for (at, (kind, count)) in shown.enumerate() {
        if at > 0 {
            out.extend([Span::gap(1), Span::sign("·", Role::Ghost), Span::gap(1)]);
        }
        out.push(Span::thin(kind.word().to_lowercase(), Role::Muted));
        out.push(Span::gap(1));
        out.push(Span::thin(count.to_string(), Role::Faint));
    }
    out
}

/// `+12 -3`: what was added and removed; a zero writes nothing.
pub(super) fn changes<'a>((added, removed): (u32, u32)) -> Vec<Span<'a>> {
    let signed = [(added, Role::Ok, '+'), (removed, Role::Bad, '-')];
    let mut out = Vec::new();
    for (count, role, sign) in signed.into_iter().filter(|(count, ..)| *count > 0) {
        if !out.is_empty() {
            out.push(Span::gap(1));
        }
        out.push(Span::thin(format!("{sign}{count}"), role));
    }
    out
}

/// `text` cut to `cols` characters from its start, `…` where it was cut.
pub(super) fn cut_start(text: &str, cols: usize) -> String {
    let count = text.chars().count();
    if count <= cols {
        return text.to_string();
    }
    let kept: String = text.chars().skip(count + 1 - cols.max(1)).collect();
    if cols == 0 {
        kept
    } else {
        format!("…{kept}")
    }
}

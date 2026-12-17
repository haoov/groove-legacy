//! An entry's rows: the user's words and chips, the agent's words, a failure, a tool, a stop.

use groove_types::Timestamp;
use groove_types::chat::{Entry, Tool};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::attached::Chip;
use super::grid::{GUTTER, Out, wrap};
use super::parts::{after, marked};
use crate::views::grid::{Ground, Row, Since, Span, prose};

/// The cells an age is centred for.
const AGE: usize = 2;

pub(super) fn rows<'a>(out: &mut Out<'a, '_>, entry: &'a Entry, at: Option<Timestamp>) {
    let cols = out.seen.cols;
    match entry {
        Entry::You(text) => you(out, text, true),
        Entry::Said(text) => {
            let seen = (out.seen.said, cols);
            for row in prose::rows(seen, text, (Role::Text, 0), &Row::blank()) {
                out.push(row);
            }
        }
        Entry::Glance(glance) => super::steps::rows(out, glance),
        Entry::Edit(_) => super::edits::rows(out, std::slice::from_ref(entry)),
        Entry::Subagent(sub) => super::subagent::rows(out, sub),
        Entry::Failed(text) => failed(out, text, at),
        Entry::Proposed(one) => super::proposed::rows(out, one),
        Entry::Tool(tool) => out.push(called(tool)),
        Entry::Interrupted => out.push(interrupted(at, cols)),
    }
}

/// The user's command chips, then their words after the gutter's `›`.
pub(super) fn you<'a>(out: &mut Out<'a, '_>, text: &'a str, sent: bool) {
    let (chips, text) = super::attached::parsed(text);
    for chip in chips {
        out.push(chipped(chip));
    }
    let role = if sent { Role::Text } else { Role::Faint };
    let pieces = wrap(text.trim_end(), out.seen.cols - GUTTER);
    for (at, piece) in pieces.into_iter().enumerate() {
        let mut row = if at == 0 {
            marked(Span::sign("›", Role::Accent))
        } else {
            after()
        };
        row.push(Span::thin(piece, role));
        out.push(row);
    }
}

/// `$ cargo test  exit 101  40 lines` on the terminal's ground, as wide as it reads.
fn chipped<'a>(chip: Chip) -> Row<'a> {
    let mut row = marked(Span::sign("›", Role::Accent));
    row.push(Span::gap(1))
        .push(Span::thin(format!("$ {}", chip.line), Role::Text));
    if let Some(exit) = chip.exit {
        let role = if exit == 0 { Role::Ghost } else { Role::Bad };
        row.push(Span::gap(2))
            .push(Span::thin(format!("exit {exit}"), role));
    }
    row.push(Span::gap(2))
        .push(Span::thin(format!("{} lines", chip.lines), Role::Ghost))
        .push(Span::gap(1));
    (row.ground, row.inset) = (Ground::Boxed(row.width() - GUTTER), GUTTER);
    row
}

/// `✕ what failed`, tinted red, and when; the rest under it.
fn failed<'a>(out: &mut Out<'a, '_>, text: &'a str, at: Option<Timestamp>) {
    let (title, rest) = text.split_once('\n').unwrap_or((text, ""));
    let mut row = marked(Span::icon(Mark::Close, Role::Bad));
    row.push(Span::named(title.trim_end_matches([':', '.']), Role::Bad));
    if let Some(at) = at {
        row.end = vec![Span::since(Since::Ago(at), Role::Ghost)];
    }
    row.ground = Ground::Tint(Role::Bad);
    out.push(row);
    for piece in wrap(rest.trim(), out.seen.cols - GUTTER) {
        let mut row = after();
        row.push(Span::thin(piece, Role::Faint));
        row.ground = Ground::Tint(Role::Bad);
        out.push(row);
    }
}

/// `──── Interrupted by you · 2m ────` across the column.
fn interrupted<'a>(at: Option<Timestamp>, cols: usize) -> Row<'a> {
    let said = Span::thin(" Interrupted by you ", Role::Ghost);
    let when = at.map(|at| {
        [
            Span::thin("· ", Role::Ghost),
            Span::since(Since::Ago(at), Role::Ghost),
        ]
    });
    let wide = said.width() + when.as_ref().map_or(0, |_| AGE + 3);
    let mut row = Row::of(vec![
        Span::sign("─".repeat(cols.saturating_sub(wide) / 2), Role::Ghost),
        said,
    ]);
    row.spans.extend(when.into_iter().flatten());
    row.push(Span::gap(usize::from(at.is_some())));
    row.push(Span::sign("─".repeat(cols), Role::Ghost));
    row
}

/// Another tool: its name, what it was given, and how it stands.
fn called<'a>(tool: &'a Tool) -> Row<'a> {
    let (word, role) = match tool.failed {
        None => ("running", Role::Working),
        Some(true) => ("failed", Role::Bad),
        Some(false) => ("done", Role::Ghost),
    };
    let mut row = after();
    row.push(Span::thin(tool.name.as_str(), Role::Faint));
    if let Some(detail) = &tool.detail {
        row.push(Span::gap(1))
            .push(Span::thin(detail.as_str(), Role::Muted));
    }
    row.end = vec![Span::thin(word, role)];
    row
}

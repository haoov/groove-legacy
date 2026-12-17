//! Reads, searches, commands and calls back to back, folded into one row counted in words;
//! opened, each step's target wrapped and the last lines it printed, set in under it.

use groove_types::chat::{Glance, Step};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::lasted;

use super::grid::{GUTTER, Out, wrap};
use super::parts::{after, tally};
use crate::hit::Target;
use crate::views::grid::{Fold, Ground, Look, Row, Span};

/// The last lines of a command's output an opened block shows.
const OUTPUT_LINES: usize = 8;

/// What opens or folds the block: its first command, else when it began.
pub(crate) fn key(glance: &Glance) -> String {
    match glance.runs().next() {
        Some(run) => run.id.clone(),
        None => format!("glance@{}", glance.since.map_or(0, |at| at.seconds())),
    }
}

fn output(step: &Step) -> Option<&str> {
    let run = step.run.as_ref()?;
    run.output.as_deref().filter(|one| !one.trim().is_empty())
}

/// The last lines of what `text` printed.
fn tail(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(OUTPUT_LINES)..].to_vec()
}

fn failed(step: &Step) -> bool {
    step.run.as_ref().is_some_and(|one| one.failed)
}

/// How long the step `at` took, when it took any.
fn took(glance: &Glance, at: usize) -> Option<String> {
    glance.took(at).filter(|one| !one.is_zero()).map(lasted)
}

/// The head row; opened, a row for each piece of each step's target, then what it printed.
pub(super) fn rows<'a>(out: &mut Out<'a, '_>, glance: &'a Glance) {
    if glance.steps.is_empty() {
        return;
    }
    let open = out.seen.opened.contains(&key(glance));
    out.push(head(glance, open));
    if !open {
        return;
    }
    let word = |step: &Step| step.kind.word().chars().count();
    let kinds = glance.steps.iter().map(word).max().unwrap_or(0);
    for (at, step) in glance.steps.iter().enumerate() {
        let took = took(glance, at);
        let timed = took.as_ref().map_or(0, |one| one.chars().count() + 1);
        let room = out.seen.cols.saturating_sub(GUTTER + kinds + 1 + timed);
        let role = if failed(step) { Role::Bad } else { Role::Muted };
        let mut pieces = wrap(step.target.trim(), room);
        if pieces.is_empty() {
            pieces.push(String::new());
        }
        for (n, piece) in pieces.into_iter().enumerate() {
            let mut row = after();
            if n == 0 {
                row.push(Span::thin(step.kind.word().to_lowercase(), Role::Faint));
                row.end = took
                    .iter()
                    .map(|one| Span::thin(one.clone(), Role::Ghost))
                    .collect();
            }
            row.to(GUTTER + kinds + 1).push(Span::thin(piece, role));
            out.push(row);
        }
        for line in output(step).map(tail).unwrap_or_default() {
            out.push(printed(line, failed(step)));
        }
    }
}

/// `▸ read 3 · ran 1 … 4s`: the block folded or opened, a click away.
fn head<'a>(glance: &Glance, open: bool) -> Row<'a> {
    let target = Target::Commands(key(glance));
    let mut fold = Fold::new(Look::Node(0, Role::Ghost), tally(glance), (target, open));
    let whole = glance.since.zip(glance.until).map(|(a, b)| a.age_at(b));
    if let Some(took) = whole.filter(|one| !one.is_zero()).map(lasted) {
        fold.end = vec![Span::thin(took, Role::Ghost)];
    }
    fold.head(0)
}

/// A line a command printed, set in on the terminal's ground.
fn printed<'a>(text: &'a str, failed: bool) -> Row<'a> {
    let mut row = Row::blank();
    let role = if failed { Role::Bad } else { Role::Faint };
    row.to(GUTTER * 2).push(Span::thin(text, role));
    (row.ground, row.inset) = (Ground::Deep, GUTTER * 2);
    row
}

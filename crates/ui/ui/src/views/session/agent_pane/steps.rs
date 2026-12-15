//! Reads, searches, commands and calls back to back, folded into one row counted in words;
//! opened, each step's target wrapped and the last lines it printed, set in under it.

use groove_gfx::Rect;
use groove_types::chat::{Glance, Step};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::Panel;
use groove_ui_kit::text::{Label, lasted};
use groove_ui_kit::widgets::glass_hoverable;

use super::grid::{GUTTER, Line, Seen, wrap};
use super::parts::{after, cut, gutter, tally};
use crate::ctx::Ctx;
use crate::hit::Target;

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
pub(super) fn lines<'a>(glance: &'a Glance, seen: &Seen) -> Vec<Line<'a>> {
    if glance.steps.is_empty() {
        return Vec::new();
    }
    let open = seen.opened.contains(&key(glance));
    let mut out = vec![Line::Steps(glance, open)];
    if !open {
        return out;
    }
    let word = |step: &Step| step.kind.word().chars().count();
    let kinds = glance.steps.iter().map(word).max().unwrap_or(0);
    for (at, step) in glance.steps.iter().enumerate() {
        let timed = took(glance, at).map_or(0, |one| one.chars().count() + 1);
        let room = seen.cols.saturating_sub(GUTTER + kinds + 1 + timed);
        let mut pieces = wrap(step.target.trim(), room);
        if pieces.is_empty() {
            pieces.push(String::new());
        }
        out.extend(pieces.into_iter().enumerate().map(|(n, piece)| Line::Step {
            glance,
            at,
            piece,
            first: n == 0,
            kinds,
        }));
        let printed = output(step).map(tail).unwrap_or_default();
        out.extend(
            printed
                .into_iter()
                .map(|one| Line::Printed(one, failed(step))),
        );
    }
    out
}

/// `▸ read 3 · ran 1 … 4s`: the block folded or opened, a click away.
pub(super) fn head(ctx: &mut Ctx, line: Rect, glance: &Glance, open: bool) {
    glass_hoverable(ctx, line, Target::Commands(key(glance)));
    let mark = if open { "▾" } else { "▸" };
    let mut room = gutter(ctx, line, mark, Role::Ghost);
    let whole = glance.since.zip(glance.until).map(|(a, b)| a.age_at(b));
    if let Some(took) = whole.filter(|one| !one.is_zero()).map(lasted) {
        Label::new(&took, ctx.styles.body(Role::Ghost)).right(ctx, &mut room, 0.0);
    }
    tally(ctx, &mut room, glance);
}

/// One row of a step: its kind in its column, a piece of its target, its time on the first.
pub(super) fn step(
    ctx: &mut Ctx,
    line: Rect,
    (glance, at): (&Glance, usize),
    piece: &str,
    (first, kinds): (bool, usize),
) {
    let mut room = after(ctx, line, GUTTER);
    if first {
        if let Some(took) = took(glance, at) {
            Label::new(&took, ctx.styles.body(Role::Ghost)).right(ctx, &mut room, 0.0);
        }
        let word = glance.steps[at].kind.word().to_lowercase();
        Label::new(&word, ctx.styles.body(Role::Faint)).draw(ctx, room);
    }
    let role = if failed(&glance.steps[at]) {
        Role::Bad
    } else {
        Role::Muted
    };
    let room = after(ctx, room, kinds + 1);
    cut(ctx, room, piece, role);
}

/// A line a command printed, set in on the terminal's ground.
pub(super) fn printed(ctx: &mut Ctx, line: Rect, text: &str, failed: bool) {
    let room = after(ctx, line, GUTTER + GUTTER);
    Panel::default().ground(ctx.styles.deep()).draw(ctx, room);
    let role = if failed { Role::Bad } else { Role::Faint };
    cut(ctx, room, text, role);
}

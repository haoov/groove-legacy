//! One row of the conversation's grid, drawn by what it shows.

use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::Timestamp;
use groove_types::chat::Tool;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::markdown;
use groove_ui_kit::text::{Label, ago, row};

use super::grid::{GUTTER, Line};
use super::parts::{after, cell, cut, gutter, read, rule, tinted};
use crate::ctx::Ctx;
use crate::hit::Target;

pub(super) fn draw(ctx: &mut Ctx, line: Rect, open: &Open, one: &Line) {
    match one {
        Line::Blank => {}
        Line::Rule { agent, at, waits } => rule(ctx, line, (*agent, *at, *waits)),
        Line::You { text, first, sent } => {
            let room = match first {
                true => gutter(ctx, line, "›", Role::Accent),
                false => after(ctx, line, GUTTER),
            };
            let role = if *sent { Role::Text } else { Role::Faint };
            read(ctx, room, text, role);
        }
        Line::Chip(chip) => {
            let room = gutter(ctx, line, "›", Role::Accent);
            super::attached::draw(ctx, room, chip);
        }
        Line::Said(rows, at) => {
            let link = |url: &str| Target::Link(url.to_string());
            markdown::thin_row(ctx, line, &rows[*at], Role::Text, &link);
        }
        Line::Steps(glance, open) => super::steps::head(ctx, line, glance, *open),
        Line::Step {
            glance,
            at,
            piece,
            first,
            kinds,
        } => super::steps::step(ctx, line, (glance, *at), piece, (*first, *kinds)),
        Line::Printed(text, failed) => super::steps::printed(ctx, line, text, *failed),
        Line::Edits(edits) => super::edits::head(ctx, line, edits),
        Line::File(edit) => super::edits::file(ctx, open, line, edit),
        Line::Sent(sub, open) => super::subagent::head(ctx, line, sub, *open),
        Line::Tally(steps) => super::subagent::tallied(ctx, line, steps),
        Line::Answer(text) => super::subagent::answer(ctx, line, text),
        Line::Failed(title, at) => failed(ctx, line, title, *at),
        Line::Told(text) => {
            tinted(ctx, line, Role::Bad);
            let room = after(ctx, line, GUTTER);
            cut(ctx, room, text, Role::Faint);
        }
        Line::Interrupted(at) => interrupted(ctx, line, *at),
        Line::Tool(tool) => called(ctx, line, tool),
        Line::Proposal(one, stands, part) => super::proposed::draw(ctx, line, (one, *stands), part),
    }
}

/// `✕ what failed`, tinted red, and when.
fn failed(ctx: &mut Ctx, line: Rect, title: &str, at: Option<Timestamp>) {
    tinted(ctx, line, Role::Bad);
    let mut room = gutter(ctx, line, "✕", Role::Bad);
    if let Some(at) = at {
        let said = ago(at.age_at(ctx.now));
        Label::new(&said, ctx.styles.body(Role::Ghost)).right(ctx, &mut room, 0.0);
    }
    Label::new(title, ctx.styles.label(Role::Bad)).draw(ctx, room);
}

/// `──── Interrupted by you · 2m ────` across the column.
fn interrupted(ctx: &mut Ctx, line: Rect, at: Option<Timestamp>) {
    let said = match at {
        Some(at) => format!(" Interrupted by you · {} ", ago(at.age_at(ctx.now))),
        None => " Interrupted by you ".to_string(),
    };
    let cols = (line.w / cell(ctx)) as usize;
    let left = cols.saturating_sub(said.chars().count()) / GUTTER;
    let right = cols.saturating_sub(said.chars().count() + left);
    let drawn = format!("{}{said}{}", "─".repeat(left), "─".repeat(right));
    row(ctx, line, 0.0, &drawn, ctx.styles.body(Role::Ghost));
}

/// Another tool: its name, what it was given, and how it stands.
fn called(ctx: &mut Ctx, line: Rect, tool: &Tool) {
    let mut room = after(ctx, line, GUTTER);
    let gap = cell(ctx);
    let (word, role) = match tool.failed {
        None => ("running", Role::Working),
        Some(true) => ("failed", Role::Bad),
        Some(false) => ("done", Role::Ghost),
    };
    Label::new(word, ctx.styles.body(role)).right(ctx, &mut room, gap);
    Label::new(&tool.name, ctx.styles.body(Role::Faint)).left(ctx, &mut room, gap);
    if let Some(detail) = &tool.detail {
        cut(ctx, room, detail, Role::Muted);
    }
}

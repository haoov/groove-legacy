//! What the conversation's rows share: the cell, a turn's rule, a gutter mark, the steps' tally.

use groove_gfx::{Edges, Rect};
use groove_types::Timestamp;
use groove_types::chat::{Glance, Kind};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::Panel;
use groove_ui_kit::text::{Label, ago, elide, row};
use groove_ui_kit::widgets::glass_hoverable;

use super::grid::GUTTER;
use crate::ctx::Ctx;
use crate::hit::Target;

/// One character's width of the conversation's font.
pub(crate) fn cell(ctx: &mut Ctx) -> f32 {
    let style = ctx.styles.body(Role::Text);
    ctx.measure("0", &style)
}

/// `line` past its first `cols` cells.
pub(crate) fn after(ctx: &mut Ctx, line: Rect, cols: usize) -> Rect {
    let left = cols as f32 * cell(ctx);
    line.pad(Edges {
        left: left.min(line.w),
        ..Edges::all(0.0)
    })
}

/// `text` on `line`, cut with `…` where it would run past.
pub(crate) fn cut(ctx: &mut Ctx, line: Rect, text: &str, role: Role) {
    cut_in(ctx, line, text, (role, false));
}

/// Words to read on `line`, in the light face.
pub(crate) fn read(ctx: &mut Ctx, line: Rect, text: &str, role: Role) {
    cut_in(ctx, line, text, (role, true));
}

fn cut_in(ctx: &mut Ctx, line: Rect, text: &str, (role, thin): (Role, bool)) {
    let style = match thin {
        true => ctx.styles.thin(role),
        false => ctx.styles.body(role),
    };
    let shown = elide(ctx, text, &style, line.w);
    row(ctx, line, 0.0, &shown, style);
}

pub(crate) fn tinted(ctx: &mut Ctx, line: Rect, role: Role) {
    Panel::default()
        .ground(ctx.styles.band_tint(role))
        .draw(ctx, line);
}

/// `── you · 4m ──────`: who opens the turn and when, the rule running to the column's end.
pub(super) fn rule(ctx: &mut Ctx, line: Rect, (agent, at, waits): (bool, Option<Timestamp>, bool)) {
    let (name, role) = if agent {
        ("agent", Role::Accent)
    } else {
        ("you", Role::Ghost)
    };
    let when = match (waits, at) {
        (true, _) => " · waits".to_string(),
        (_, Some(at)) => format!(" · {}", ago(at.age_at(ctx.now))),
        _ => String::new(),
    };
    let said = format!("── {name}{when} ");
    let cols = (line.w / cell(ctx)) as usize;
    let dashes = cols.saturating_sub(said.chars().count());
    let drawn = format!("{said}{}", "─".repeat(dashes));
    row(ctx, line, 0.0, &drawn, ctx.styles.body(role));
}

/// A mark in the gutter at the left of `line`; returns the room after it.
pub(super) fn gutter(ctx: &mut Ctx, line: Rect, mark: &str, role: Role) -> Rect {
    Label::new(mark, ctx.styles.body(role)).draw(ctx, line);
    after(ctx, line, GUTTER)
}

/// `read 3 · searched 2 · ran 1`: each kind of step that happened, its word then its count.
pub(super) fn tally(ctx: &mut Ctx, room: &mut Rect, glance: &Glance) {
    let counted = Kind::ALL.map(|kind| (kind, glance.count(kind)));
    let shown = counted.into_iter().filter(|(_, count)| *count > 0);
    let gap = cell(ctx);
    for (at, (kind, count)) in shown.enumerate() {
        if at > 0 {
            Label::new("·", ctx.styles.body(Role::Ghost)).left(ctx, room, gap);
        }
        let word = kind.word().to_lowercase();
        Label::new(&word, ctx.styles.body(Role::Muted)).left(ctx, room, gap);
        let count = count.to_string();
        Label::new(&count, ctx.styles.body(Role::Faint)).left(ctx, room, gap);
    }
}

/// `r run  e edit`: each key in the accent, its word after it, the pair a click.
pub(crate) fn keys(ctx: &mut Ctx, room: Rect, acts: &[(char, &str, Target)]) {
    let mut from = 0;
    for (key, word, target) in acts {
        let wide = word.chars().count() + 2;
        let mut slot = cells(ctx, room, (from, wide));
        from += wide + GUTTER;
        glass_hoverable(ctx, slot, target.clone());
        let key = key.to_string();
        let gap = cell(ctx);
        Label::new(&key, ctx.styles.label(Role::Accent)).left(ctx, &mut slot, gap);
        Label::new(word, ctx.styles.body(Role::Muted)).draw(ctx, slot);
    }
}

/// The `wide` cells of `line` from cell `from`.
pub(crate) fn cells(ctx: &mut Ctx, line: Rect, (from, wide): (usize, usize)) -> Rect {
    let room = after(ctx, line, from);
    let right = (room.w - wide as f32 * cell(ctx)).max(0.0);
    room.pad(Edges {
        right,
        ..Edges::all(0.0)
    })
}

//! `▾ TITLE ──── [ONE] TWO fix`: a section's rule, every character on a cell.

use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row;

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::agent_pane::parts::{cell, cells};

/// Characters on the grid: their text, their role, what a click on them does.
pub(crate) type Piece = (String, Role, Option<Target>);

/// What a rule names: its fold's key, its title, the title's role, whether it stands open.
pub(crate) struct Named<'a> {
    pub key: &'a str,
    pub title: &'a str,
    pub role: Role,
    pub open: bool,
}

/// The fold and the title, the dashes, then `end` against the right edge.
pub(crate) fn rule(ctx: &mut Ctx, line: Rect, named: Named, end: Vec<Piece>) {
    let fold = if named.open { "▾" } else { "▸" };
    let head = named.title.chars().count() + 2;
    put(ctx, line, (0, fold), (Role::Faint, false));
    put(ctx, line, (2, named.title), (named.role, true));
    let at = cells(ctx, line, (0, head));
    ctx.hit(at, Target::CardFold(named.key.to_string()));
    let cols = (line.w / cell(ctx)).floor() as usize;
    let wide: usize = end.iter().map(|(text, ..)| text.chars().count()).sum();
    let from = cols.saturating_sub(wide);
    let dashes = "─".repeat(from.saturating_sub(head + 2));
    put(ctx, line, (head + 1, &dashes), (fade(named.role), false));
    pieces(ctx, line, from, end);
}

/// `pieces` from cell `at`, each a click where it has a target; returns the cell after them.
pub(crate) fn pieces(ctx: &mut Ctx, line: Rect, mut at: usize, pieces: Vec<Piece>) -> usize {
    for (text, role, target) in pieces {
        let wide = text.chars().count();
        put(ctx, line, (at, &text), (role, true));
        if let Some(target) = target {
            let on = cells(ctx, line, (at, wide));
            ctx.hit(on, target);
        }
        at += wide;
    }
    at
}

/// `text` on `line` from cell `at`, in the label's weight when `named`.
pub(crate) fn put(
    ctx: &mut Ctx,
    line: Rect,
    (at, text): (usize, &str),
    (role, named): (Role, bool),
) {
    let room = cells(ctx, line, (at, text.chars().count()));
    let style = match named {
        true => ctx.styles.label(role),
        false => ctx.styles.body(role),
    };
    row(ctx, room, 0.0, text, style);
}

/// The rule in the section's colour, quieter than its name.
fn fade(role: Role) -> Role {
    match role {
        Role::Faint => Role::Ghost,
        other => other,
    }
}

/// One tab: `[WORD]` when chosen, ` WORD ` otherwise, the whole of it a click.
pub(crate) fn tab(end: &mut Vec<Piece>, label: &str, (chosen, target): (bool, Target)) {
    let (open, close, role) = match chosen {
        true => ("[", "]", Role::Text),
        false => (" ", " ", Role::Faint),
    };
    let hit = Some(target);
    end.push((open.to_string(), Role::Accent, hit.clone()));
    end.push((label.to_string(), role, hit.clone()));
    end.push((close.to_string(), Role::Accent, hit));
}

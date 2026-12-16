//! `▾ TITLE ──── [ONE] TWO fix`: a section's rule, every character on a cell.

use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row;

use std::borrow::Cow;

use super::row::{Face, Fold, Row, RowKey, Span};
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

/// `text` on `line` from cell `at`: thin, or regular when `named`.
pub(crate) fn put(
    ctx: &mut Ctx,
    line: Rect,
    (at, text): (usize, &str),
    (role, named): (Role, bool),
) {
    let room = cells(ctx, line, (at, text.chars().count()));
    let style = match named {
        true => ctx.styles.body(role),
        false => ctx.styles.thin(role),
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

/// `text` cut to `cols` characters from its end, `…` where it was cut.
pub(crate) fn cut_end(text: &str, cols: usize) -> String {
    let count = text.chars().count();
    if count <= cols {
        return text.to_string();
    }
    let kept: String = text.chars().take(cols.saturating_sub(1)).collect();
    if cols == 0 { kept } else { kept + "…" }
}

/// `start` from the left, `end` against the right; `start` cut where they would meet.
pub(crate) fn ends(ctx: &mut Ctx, line: Rect, (start, end): (Vec<Piece>, Vec<Piece>)) {
    let cols = (line.w / cell(ctx)).floor() as usize;
    let wide: usize = end.iter().map(|(text, ..)| text.chars().count()).sum();
    let from = cols.saturating_sub(wide);
    let mut room = from.saturating_sub(1);
    let mut kept = Vec::new();
    for (text, role, target) in start {
        let shown = cut_end(&text, room);
        room = room.saturating_sub(shown.chars().count());
        kept.push((shown, role, target));
    }
    pieces(ctx, line, 0, kept);
    pieces(ctx, line, from, end);
}

/// `▾ TITLE ──── end` as a row `cols` wide: its fold and title fold it, back to `head`.
pub(crate) fn ruled<'a>(
    named: Named,
    end: Vec<Span<'a>>,
    (cols, head): (usize, RowKey),
) -> Row<'a> {
    let target = Target::CardFold(named.key.to_string());
    let titled = named.title.chars().count() + 2;
    let wide: usize = end.iter().map(Span::width).sum();
    let dashes = "─".repeat(cols.saturating_sub(wide).saturating_sub(titled + 2));
    let fold = if named.open { "▾ " } else { "▸ " };
    let mut row = Row::of(vec![
        Span::sign(fold, Role::Faint).on(target.clone()),
        Span::named(named.title.to_string(), named.role).on(target.clone()),
        Span::gap(1),
        Span::sign(dashes, fade(named.role)),
    ]);
    row.end = end;
    row.fold = Some(Fold { target, head });
    row
}

/// One tab at a rule's end: `[WORD]` when chosen, ` WORD ` otherwise, the whole of it a click.
pub(crate) fn tabbed<'a>(end: &mut Vec<Span<'a>>, label: String, (chosen, target): (bool, Target)) {
    let (open, close, role) = match chosen {
        true => ("[", "]", Role::Text),
        false => (" ", " ", Role::Faint),
    };
    end.push(Span::sign(open, Role::Accent).on(target.clone()));
    end.push(Span::named(label, role).on(target.clone()));
    end.push(Span::sign(close, Role::Accent).on(target));
}

/// `r reply  x resolve`: each key in the accent, its word after it, the pair a lit click.
pub(crate) fn keys<'a>(
    acts: impl IntoIterator<Item = (char, &'static str, Target)>,
) -> Vec<Span<'a>> {
    let mut out = Vec::new();
    for (key, word, target) in acts {
        if !out.is_empty() {
            out.push(Span::gap(2));
        }
        let sign = |text: Cow<'a, str>, role| Span::sign(text, role).on(target.clone()).lit();
        out.push(sign(key.to_string().into(), Role::Accent).face(Face::Named));
        out.push(sign(" ".into(), Role::Muted));
        out.push(sign(word.into(), Role::Muted));
    }
    out
}

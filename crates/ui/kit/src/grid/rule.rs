//! Characters on the grid's cells: pieces, tabs, keys, ends cut to fit.

use crate::base::style::Role;
use crate::text::row;
use groove_gfx::Rect;

use std::borrow::Cow;

use unicode_width::UnicodeWidthChar;

use super::cells::{cell, cells};
use super::row::{Face, Span};
use super::width;
use crate::base::ctx::{App, Ctx};

/// Characters on the grid: their text, their role, what a click on them does.
pub type Piece<T> = (String, Role, Option<T>);

type Pieces<T> = Vec<Piece<T>>;

/// `pieces` from cell `at`, each a click where it has a target; returns the cell after them.
pub fn pieces<A: App>(
    ctx: &mut Ctx<'_, A>,
    line: Rect,
    mut at: usize,
    pieces: Vec<Piece<A::Target>>,
) -> usize {
    for (text, role, target) in pieces {
        let wide = width(&text);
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
pub fn put<A: App>(
    ctx: &mut Ctx<'_, A>,
    line: Rect,
    (at, text): (usize, &str),
    (role, named): (Role, bool),
) {
    let room = cells(ctx, line, (at, width(text)));
    let style = match named {
        true => ctx.styles.body(role),
        false => ctx.styles.thin(role),
    };
    row(ctx, room, 0.0, text, style);
}

/// One tab: `[WORD]` when chosen, ` WORD ` otherwise, the whole of it a click.
pub fn tab<T: Clone>(end: &mut Vec<Piece<T>>, label: &str, (chosen, target): (bool, T)) {
    let (open, close, role) = match chosen {
        true => ("[", "]", Role::Text),
        false => (" ", " ", Role::Faint),
    };
    let hit = Some(target);
    end.push((open.to_string(), Role::Accent, hit.clone()));
    end.push((label.to_string(), role, hit.clone()));
    end.push((close.to_string(), Role::Accent, hit));
}

/// `text` cut to `cols` cells from its end, `…` where a character was lost.
pub fn cut_end(text: &str, cols: usize) -> String {
    let text = if width(text) <= cols {
        text
    } else {
        text.trim_end()
    };
    if width(text) <= cols {
        return text.to_string();
    }
    let kept = cut(text, cols.saturating_sub(1));
    if cols == 0 { kept } else { kept + "…" }
}

/// The characters of `text` that fit in `cols` cells.
pub fn cut(text: &str, cols: usize) -> String {
    let mut taken = 0;
    let fits = |one: &char| {
        taken += UnicodeWidthChar::width(*one).unwrap_or(0);
        taken <= cols
    };
    text.chars().take_while(fits).collect()
}

/// `start` from the left, `end` against the right; `start` cut where they would meet.
pub fn ends<A: App>(
    ctx: &mut Ctx<'_, A>,
    line: Rect,
    (start, end): (Pieces<A::Target>, Pieces<A::Target>),
) {
    let cols = (line.w / cell(ctx)).floor() as usize;
    let wide: usize = end.iter().map(|(text, ..)| width(text)).sum();
    let from = cols.saturating_sub(wide);
    let mut room = from.saturating_sub(1);
    let mut kept = Vec::new();
    for (text, role, target) in start {
        let shown = cut_end(&text, room);
        room = room.saturating_sub(width(&shown));
        kept.push((shown, role, target));
    }
    pieces(ctx, line, 0, kept);
    pieces(ctx, line, from, end);
}

/// `r reply  x resolve`: each key in the accent, its word after it, the pair a lit click.
pub fn keys<'a, T: Clone>(
    acts: impl IntoIterator<Item = (char, &'static str, T)>,
) -> Vec<Span<'a, T>> {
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

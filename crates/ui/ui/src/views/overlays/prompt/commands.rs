//! What the band lists: the `/` offers under their heads, or the `:` line's rows.

use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::COMPLETION_ROWS;
use groove_ui_kit::shape::{band, hairline};
use groove_ui_kit::widgets::Offer;

use crate::ctx::Ctx;
use crate::grid::{Row, Span, here_ground, paint, width};
use crate::hit::Target;

/// The rows listed: `own` of them the agent's, each name after `sign`; heads only after `/`.
pub(super) struct Listed<'a> {
    pub offers: Vec<Offer<'a>>,
    pub own: usize,
    pub sign: &'static str,
}

impl Listed<'_> {
    fn heads(&self) -> bool {
        !self.sign.is_empty()
    }
}

/// The offers in sight around the `chosen` one, and how many group heads stand among them.
fn window(listed: &Listed, chosen: usize) -> (std::ops::Range<usize>, usize) {
    let (offers, own) = (&listed.offers, listed.own);
    let shown = COMPLETION_ROWS.min(offers.len());
    let chosen = chosen.min(offers.len().saturating_sub(1));
    let first = chosen
        .saturating_sub(shown.saturating_sub(1))
        .min(offers.len() - shown);
    let window = first..first + shown;
    let heads = [0, own]
        .into_iter()
        .filter(|at| window.contains(at))
        .count();
    let heads = heads - usize::from(own == 0 && window.contains(&0));
    (window, heads * usize::from(listed.heads()))
}

/// How many rows the offers take in the band, their group heads counted; none without one.
pub(super) fn rows(listed: &Listed, chosen: usize) -> usize {
    if listed.offers.is_empty() {
        return 0;
    }
    let (window, heads) = window(listed, chosen);
    window.len() + heads
}

/// The offers in `rect`, a `row` tall each, the chosen one held.
pub(super) fn draw(ctx: &mut Ctx, (rect, row): (Rect, f32), listed: &Listed, chosen: usize) {
    if listed.offers.is_empty() {
        return;
    }
    hairline(ctx, rect, ctx.styles.panel_edge());
    let chosen = chosen.min(listed.offers.len() - 1);
    for (at, (one, held)) in shown(listed, chosen).into_iter().enumerate() {
        let line = band(rect, at as f32 * row, row);
        if held {
            here_ground(ctx, line);
        }
        paint(ctx, line, &one);
    }
}

/// The rows in sight around the `chosen` offer, each with whether it is the chosen one.
fn shown<'a>(listed: &'a Listed, chosen: usize) -> Vec<(Row<'a>, bool)> {
    let (offers, own, sign) = (&listed.offers, listed.own, listed.sign);
    let (window, _) = window(listed, chosen);
    let widest = offers[window.clone()]
        .iter()
        .map(|one| width(sign) + width(one.label))
        .max()
        .unwrap_or_default();
    let mut rows = Vec::new();
    for at in window {
        if listed.heads() && (at == own || (at == 0 && own > 0)) {
            let (word, count) = match at < own {
                true => ("THE AGENT", own),
                false => ("GROOVE", offers.len() - own),
            };
            let head = Span::thin(format!("{word} · {count}"), Role::Ghost);
            rows.push((Row::of(vec![Span::gap(1), head]), false));
        }
        rows.push((offer(&offers[at], (widest, sign), at), at == chosen));
    }
    rows
}

/// One offer: its name after `sign`, then what it does.
fn offer<'a>(one: &Offer<'a>, (widest, sign): (usize, &str), at: usize) -> Row<'a> {
    let name = format!("{sign}{}", one.label);
    let gap = widest.saturating_sub(width(&name)) + 2;
    let mut row = Row::of(vec![
        Span::gap(1),
        Span::thin(name, Role::Text),
        Span::gap(gap),
        Span::thin(one.detail, Role::Faint),
    ]);
    row.target = Some(Target::Offered(at));
    row
}

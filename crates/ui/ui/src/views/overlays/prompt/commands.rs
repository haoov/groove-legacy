//! What the band lists: the `/` offers under their heads, or the `:` line's rows.

use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::COMPLETION_ROWS;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::hairline;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Offer, glass_chosen, glass_hoverable};

use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::widgets::cap;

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

/// The offers in `rect`, rows of `row` height, the agent's `own` first, each group under its head.
pub(super) fn draw(ctx: &mut Ctx, (rect, row): (Rect, f32), listed: &Listed, chosen: usize) {
    let (offers, own, sign) = (&listed.offers, listed.own, listed.sign);
    if offers.is_empty() {
        return;
    }
    hairline(ctx, rect, ctx.styles.panel_edge());
    let (window, _) = window(listed, chosen);
    let mut room = rect;
    let widest = name_width(ctx, &offers[window.clone()], sign);
    for at in window {
        if listed.heads() && (at == own || (at == 0 && own > 0)) {
            let (word, count) = match at < own {
                true => ("the agent", own),
                false => ("groove", offers.len() - own),
            };
            let [line, rest] = column_in(room, [Spec::tall(row), Spec::fill()]);
            room = rest;
            let mut head = line.pad(Edges::across(0.0, ctx.tokens.md));
            cap(ctx, &mut head, &format!("{word} · {count}"), Role::Ghost);
        }
        let [line, rest] = column_in(room, [Spec::tall(row), Spec::fill()]);
        room = rest;
        offer(
            ctx,
            line,
            (&offers[at], widest, sign),
            (at, at == chosen.min(offers.len() - 1)),
        );
    }
}

fn name_width(ctx: &mut Ctx, offers: &[Offer], sign: &str) -> f32 {
    let style = ctx.styles.shell(Role::Text, ctx.tokens.text);
    let widths = offers
        .iter()
        .map(|one| ctx.measure(&format!("{sign}{}", one.label), &style));
    widths.collect::<Vec<_>>().into_iter().fold(0.0, f32::max)
}

/// One row: its name after `sign` in mono, then what it does.
fn offer(
    ctx: &mut Ctx,
    line: Rect,
    (one, widest, sign): (&Offer, f32, &str),
    (at, chosen): (usize, bool),
) {
    if chosen {
        glass_chosen(ctx, line);
    }
    glass_hoverable(ctx, line, Target::Offered(at));
    let mut room = line.pad(Edges::across(0.0, ctx.tokens.md));
    let name = format!("{sign}{}", one.label);
    let [slot, _, rest] = row_in(
        room,
        [Spec::wide(widest), Spec::wide(ctx.tokens.lg), Spec::fill()],
    );
    room = rest;
    Label::new(&name, ctx.styles.shell(Role::Text, ctx.tokens.text)).draw(ctx, slot);
    Label::new(one.detail, ctx.styles.shell(Role::Faint, ctx.tokens.text)).draw(ctx, room);
}

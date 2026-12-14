//! A command the agent proposed: its line and why, then RUN, EDIT and DROP, or what became of it.

use groove_gfx::{Edges, Rect};
use groove_types::chat::Proposed;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::band;
use groove_ui_kit::text::{row, rows, wrapped};
use groove_ui_kit::widgets::{Button, cap};

use super::parts::tinted;
use crate::ctx::Ctx;
use crate::hit::Target;

/// What a card does to the proposal its tool call names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProposedAct {
    Run,
    Edit,
    Drop,
}

/// What became of the proposals, by their tool call.
#[derive(Clone, Copy)]
pub(crate) struct Decided<'a> {
    pub typed: &'a [String],
    pub dropped: &'a [String],
}

/// What became of a proposal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stands {
    Waiting,
    Typed,
    Dropped,
}

impl Decided<'_> {
    pub(crate) fn of(&self, one: &Proposed) -> Stands {
        match (self.typed.contains(&one.id), self.dropped.contains(&one.id)) {
            (true, _) => Stands::Typed,
            (_, true) => Stands::Dropped,
            _ => Stands::Waiting,
        }
    }
}

fn typed(one: &Proposed) -> String {
    format!(">> {}", one.line)
}

/// How many rows its line and its reason take at `width`.
fn measured(ctx: &mut Ctx, one: &Proposed, width: f32) -> (usize, usize) {
    let inner = width - ctx.tokens.md * 2.0;
    let code = ctx.styles.code(Role::Text);
    let lines = rows(ctx, &typed(one), &code, inner).max(1);
    let body = ctx.styles.body(Role::Muted);
    let reason = one.reason.as_deref();
    (
        lines,
        reason.map_or(0, |text| rows(ctx, text, &body, inner)),
    )
}

pub(super) fn height(ctx: &mut Ctx, one: &Proposed, width: f32) -> f32 {
    let (lines, reason) = measured(ctx, one, width);
    let tokens = &ctx.tokens;
    let rows = lines as f32 * tokens.code_line + reason as f32 * tokens.line;
    (tokens.sm + tokens.row + tokens.xs) * 2.0 + rows
}

/// The card in `whole`, tinted while it waits on the user.
pub(super) fn draw(ctx: &mut Ctx, whole: Rect, one: &Proposed, stands: Stands) {
    let role = match stands {
        Stands::Waiting => Role::Accent,
        _ => Role::Ghost,
    };
    tinted(ctx, whole, role);
    let (lines, reason) = measured(ctx, one, whole.w);
    let room = whole.pad(Edges::xy(ctx.tokens.md, ctx.tokens.sm));
    let (row_tall, xs) = (ctx.tokens.row, ctx.tokens.xs);
    let [head, _, code, said, _, foot] = column_in(
        room,
        [
            Spec::tall(row_tall),
            Spec::tall(xs),
            Spec::tall(lines as f32 * ctx.tokens.code_line),
            Spec::tall(reason as f32 * ctx.tokens.line),
            Spec::tall(xs),
            Spec::tall(row_tall),
        ],
    );
    let mut head = head;
    cap(ctx, &mut head, "proposed command", role);
    let line = ctx.tokens.code_line;
    let style = ctx.styles.code(Role::Text);
    for (n, piece) in wrapped(ctx, &typed(one), &style, code.w).iter().enumerate() {
        row(ctx, band(code, n as f32 * line, line), 0.0, piece, style);
    }
    let (line, style) = (ctx.tokens.line, ctx.styles.body(Role::Muted));
    let reason = one.reason.as_deref().unwrap_or_default();
    for (n, piece) in wrapped(ctx, reason, &style, said.w).iter().enumerate() {
        row(ctx, band(said, n as f32 * line, line), 0.0, piece, style);
    }
    acts(ctx, foot, (&one.id, stands));
}

/// RUN, EDIT and DROP while it waits; once decided, what became of it.
fn acts(ctx: &mut Ctx, mut foot: Rect, (id, stands): (&str, Stands)) {
    let gap = ctx.tokens.sm;
    let hit = |act| Target::Proposed(id.to_string(), act);
    let raised = ctx.styles.panel_head();
    match stands {
        Stands::Waiting => {
            let tint = ctx.styles.band_tint(Role::Accent);
            let run = Button::new("RUN", hit(ProposedAct::Run), Role::Accent, tint);
            run.edged(ctx.styles.band_edge(Role::Accent))
                .left(ctx, &mut foot, gap);
            for (word, act) in [("EDIT", ProposedAct::Edit), ("DROP", ProposedAct::Drop)] {
                Button::new(word, hit(act), Role::Muted, raised).left(ctx, &mut foot, gap);
            }
        }
        Stands::Typed => {
            cap(ctx, &mut foot, "typed in the terminal", Role::Ok);
        }
        Stands::Dropped => {
            cap(ctx, &mut foot, "dropped", Role::Ghost);
        }
    }
}

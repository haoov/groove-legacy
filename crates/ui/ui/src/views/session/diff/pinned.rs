//! The lines held at the top of the surface: the scopes around the open file's rows.

use groove_controllers::AppState;
use groove_controllers::workspace_service::Document;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row as text_row;
use groove_ui_kit::widgets::code::rooms;

use crate::Ui;
use crate::components::{Block, Gutters};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::paint::painted;
use crate::views::session::Face;
use crate::views::session::diff::shown::Line;
use crate::views::session::stream::led;
use groove_ui_kit::base::tokens::{PINNED_DEEP, PINNED_SHARE};
use groove_ui_kit::shape::{band, shadow_under};
use groove_ui_kit::widgets::{Depth, Pane};

pub(super) fn draw(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui, gutters: Gutters) {
    let Some(doc) = super::row::edited(app, ui).map(|one| one.buffer.document()) else {
        return;
    };
    let pins = match ui.session.face() {
        Face::File => scoped(ctx, body, doc, ui),
        Face::Stream(_) => Vec::new(),
    };
    if pins.is_empty() {
        return;
    }
    let line = ctx.tokens.line;
    let held = band(body, 0.0, line * pins.len() as f32);
    let block = Block::of(ctx, gutters);
    ctx.layer();
    ctx.clipped(body, |ctx| {
        backed(ctx, held);
        for (on, at) in pins.into_iter().enumerate() {
            let row = band(body, on as f32 * line, line);
            let line = ui.session.kept.shown.of(doc, at..at + 1).pop();
            pinned(ctx, (row, block, ui.session.across()), line, at);
        }
        ctx.hit(held, Target::Pinned);
    });
}

/// Line `at` in `row`: its number in the gutter, its text as the grid paints it.
fn pinned(ctx: &mut Ctx, (row, block, across): (Rect, Block, f32), line: Option<Line>, at: usize) {
    let number = (at + 1).to_string();
    let style = ctx.styles.code(Role::Ghost);
    let cell = block.cell(ctx, row, 0);
    let wide = ctx.measure(&number, &style);
    text_row(ctx, cell, cell.w - wide, &number, style);
    let (whole, room) = rooms(ctx, row, block, across);
    let Some(line) = line else {
        return;
    };
    let text = led(0, &line.text, &line.spans);
    ctx.clipped(room, |ctx| painted(ctx, (whole, whole), &text));
}

/// The glass the pins stand on, across the surface whole.
fn backed(ctx: &mut Ctx, band: Rect) {
    shadow_under(ctx, band);
    Pane::new().depth(Depth::Floating).draw(ctx, band);
}

/// The open file's scopes whose opening lines have gone above the slot each would stand in.
fn scoped(ctx: &Ctx, body: Rect, doc: &Document, ui: &Ui) -> Vec<usize> {
    let (line, scroll) = (ctx.tokens.line, ui.session.scroll());
    let last = doc.lines().max(1).saturating_sub(1);
    let mut held: Vec<usize> = Vec::new();
    for _ in 0..=PINNED_DEEP {
        let below = ((scroll + held.len() as f32 * line) / line).ceil() as usize;
        let chain = doc.scopes(below.min(last));
        let chain = &chain[chain.len().saturating_sub(PINNED_DEEP)..];
        let gone = |(slot, start): &(usize, &usize)| {
            (**start as f32) * line < scroll + *slot as f32 * line
        };
        let next: Vec<usize> = chain
            .iter()
            .enumerate()
            .take_while(gone)
            .map(|(_, at)| *at)
            .collect();
        let next = next[..next.len().min(room(ctx, body))].to_vec();
        if next.len() <= held.len() {
            held = next;
            break;
        }
        held = next;
    }
    held
}

/// How many lines the surface will give up to what stands above it.
fn room(ctx: &Ctx, body: Rect) -> usize {
    ((body.h / PINNED_SHARE / ctx.tokens.line) as usize).max(1)
}

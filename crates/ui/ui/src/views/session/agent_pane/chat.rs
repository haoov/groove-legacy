//! The transcript's column: its grid's rows in sight at the scroll, resting on the column's foot.

use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::chat::{Chat, Entry};
use groove_ui_kit::base::ctx::Run;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::{Panel, band, ruled};
use groove_ui_kit::text::row;
use groove_ui_kit::widgets::text_band;

use super::grid::{Grid, Sight};
use super::rows::Row;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::read::{self, Line};
use crate::hit::{Scroller, Target};

const EMPTY: &str = "The conversation shows here once the agent writes its transcript.";

/// The rows in sight, resting above `ends`, clipped to the pane.
pub(super) fn draw(ctx: &mut Ctx, (open, chat): (&Open, Option<&Chat>), ui: &Ui, ends: f32) {
    let pane = ctx.app.layout.agent;
    ctx.hit(pane, Target::Chat);
    let [body, _] = column_in(
        pane,
        [
            Spec::fill(),
            Spec::tall(pane.bottom() - ends + ctx.tokens.md),
        ],
    );
    let body = body.pad(Edges::xy(ctx.tokens.xl, ctx.tokens.sm));
    let cols = (body.w / super::parts::cell(ctx)).max(0.0) as usize;
    let grid = Grid::of(chat, ui, cols);
    {
        let kept = ctx.app.hits.chat_mut();
        (kept.room, kept.cols) = (body, cols);
    }
    if grid.len() == 0 {
        let style = ctx.styles.body(Role::Faint);
        return row(ctx, band(body, 0.0, ctx.tokens.line), 0.0, EMPTY, style);
    }
    let sight = Sight {
        rows: grid.len(),
        line: ctx.tokens.line,
        room: body.h,
    };
    let scroll = ui.agent.scroll.min(sight.extent());
    ctx.app.hits.scrolls(Scroller::Chat, sight.extent());
    sent(ctx, &grid, sight);
    let runs = ctx.read(|ctx| {
        ctx.clipped(pane, |ctx| {
            held(ctx, ui, &grid, (body, sight, scroll));
            for (at, shown) in grid.rows(sight.seen(scroll)) {
                let line = band(body, sight.y(at, scroll), sight.line);
                super::entry::draw(ctx, line, open, &shown);
            }
        })
    });
    read_out(ctx, runs, pane);
    dragged(ctx, ui, pane);
}

/// The row the keys hold, on a raised ground across the column.
fn held(ctx: &mut Ctx, ui: &Ui, grid: &Grid, (body, sight, scroll): (Rect, Sight, f32)) {
    let Some(at) = ui.agent.held.and_then(|one| grid.row_of(one)) else {
        return;
    };
    let line = band(body, sight.y(at, scroll), sight.line);
    Panel::default()
        .ground(ctx.styles.here_ground())
        .draw(ctx, line);
    ruled(ctx, line, ctx.styles.here());
}

/// Each sent agent kept with the scroll that stands its head at the column's top.
fn sent(ctx: &mut Ctx, grid: &Grid, sight: Sight) {
    for (block, one) in grid.blocks.iter().enumerate() {
        if let Row::Entry {
            entry: Entry::Subagent(sub),
            ..
        } = one
            && let Some(at) = grid.row_of((block, usize::from(one.head())))
        {
            ctx.app.hits.sent_at(&sub.id, sight.topped(at));
        }
    }
}

/// The text drawn in sight, kept for a drag to read.
fn read_out(ctx: &mut Ctx, runs: Vec<Run>, room: Rect) {
    let lines = runs
        .into_iter()
        .filter(|one| one.rect.y < room.bottom() && one.rect.bottom() > room.y)
        .map(|one| line(ctx, one))
        .collect();
    ctx.app.hits.reading(lines);
}

/// A run drawn, with where each of its characters starts.
fn line(ctx: &mut Ctx, run: Run) -> Line {
    let mut edges = vec![0.0];
    let mut buf = [0; 4];
    for one in run.text.chars() {
        let wide = ctx.measure(one.encode_utf8(&mut buf), &run.style);
        edges.push(edges.last().copied().unwrap_or_default() + wide);
    }
    Line {
        rect: run.rect,
        text: run.text,
        edges,
    }
}

/// What a drag holds of the conversation, banded under its text.
fn dragged(ctx: &mut Ctx, ui: &Ui, room: Rect) {
    let Some(points) = ui.agent.held() else {
        return;
    };
    let lines = ctx.app.hits.read();
    let bands: Vec<(Rect, (f32, f32))> = read::held(lines, points)
        .into_iter()
        .map(|(at, start, end)| {
            (
                lines[at].rect,
                (lines[at].edges[start], lines[at].edges[end]),
            )
        })
        .collect();
    let color = ctx.styles.held();
    ctx.clipped(room, |ctx| {
        for (rect, span) in bands {
            text_band(ctx, rect, span, color);
        }
    });
}

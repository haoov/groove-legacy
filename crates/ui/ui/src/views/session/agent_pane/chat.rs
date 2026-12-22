//! The transcript's column: its grid's rows in sight at the scroll, resting on the column's foot.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::chat::Entry;
use groove_ui_kit::base::ctx::Run;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::band;
use groove_ui_kit::text::row;
use groove_ui_kit::widgets::text_band;

use super::grid::{self, Grid, Sight, Talk};
use super::rows::Row as Block;
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::{Blocks, Pane, Place, drawn};
use crate::hit::chat::Laid;
use crate::hit::read::{self, Line};
use crate::hit::{Hits, Scroller, Target};

const EMPTY: &str = "The conversation shows here once the agent writes its transcript.";

/// The conversation as a pane of the grid, resting on its last row.
pub(crate) struct ChatPane;

impl Pane for ChatPane {
    type Blocks<'a> = Talk<'a>;
    const SCROLLER: Scroller = Scroller::Chat;
    const ENDED: bool = true;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Chat);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<'a>> {
        let open = app.session.selected()?;
        let chat = app.agent.chat(&open.session.id);
        let grid = grid::of((chat, open), ui, cols);
        (!grid.is_empty()).then_some(grid)
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }

    fn place(ui: &Ui) -> &Place {
        &ui.agent.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.agent.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.chat()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.chat_mut()
    }
}

/// The rows in sight, resting above `ends`, clipped to the pane.
pub(super) fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, ends: f32) {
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
    let mut shown = None;
    let runs = ctx.read(|ctx| shown = drawn::<ChatPane>(ctx, app, ui, body));
    let Some((grid, sight)) = shown else {
        let style = ctx.styles.body(Role::Faint);
        return row(ctx, band(body, 0.0, ctx.tokens.line), 0.0, EMPTY, style);
    };
    sent(ctx, &grid, sight);
    read_out(ctx, runs, pane);
    dragged(ctx, ui, pane);
}

/// Each sent agent kept with the scroll that stands its head at the column's top.
fn sent(ctx: &mut Ctx, grid: &Grid, sight: Sight) {
    for (block, one) in grid.blocks.shown.iter().enumerate() {
        if let Block::Entry {
            entry: Entry::Subagent(sub),
            ..
        } = one
            && let Some(at) = grid.find((grid.blocks.key(block), 0, usize::from(one.head())))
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
    let color = ctx.styles.selection();
    ctx.clipped(room, |ctx| {
        for (rect, span) in bands {
            text_band(ctx, rect, span, color);
        }
    });
}

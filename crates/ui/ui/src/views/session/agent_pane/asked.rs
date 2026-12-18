//! What the agent asks, over the prompt, on the grid: leave to run a tool, or its questions one at a time.

mod rows;

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::chat::Permission;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band};
use groove_ui_kit::widgets::{Depth, Pane as Glass};

use crate::Ui;
use crate::components::cells::cell;
use crate::ctx::Ctx;
use crate::grid::{Grid, Pane, Place, drawn, key_of};
use crate::hit::{Hits, Scroller, Target, chat::Laid};
pub(crate) use rows::Card;

/// The selected session's first ask, and the question it stands on.
pub(crate) fn first<'a>(app: &'a AppState, ui: &Ui) -> Option<(&'a Permission, usize)> {
    let session = app.session.selected.as_ref()?;
    let one = app.agent.permissions(session).first()?;
    Some((one, ui.agent.picked(&one.id).len()))
}

/// Where the conversation ends: over the card while one asks, else over the prompt.
pub(super) fn ends(ctx: &Ctx, asked: Option<(&Permission, usize)>, prompt: Rect) -> f32 {
    asked.map_or(prompt.y, |one| card(ctx, one, prompt).y)
}

/// The card standing just over the prompt, as wide as it, as tall as its rows.
fn card(ctx: &Ctx, (asked, picked): (&Permission, usize), prompt: Rect) -> Rect {
    let (md, sm) = (ctx.tokens.md, ctx.tokens.sm);
    let cols = ((prompt.w - md * 2.0) / cell(ctx)).max(1.0) as usize;
    let all = rows::rows(asked, picked, "", cols).len();
    let tall = rows::tall(asked, picked, all) as f32 * ctx.cell.height + sm * 2.0;
    band(prompt, -(sm + tall), tall)
}

/// The first ask's card over the prompt, its command scrolled by the wheel.
pub(super) fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, prompt: Rect) {
    let Some((asked, picked)) = first(app, ui) else {
        return;
    };
    let card = card(ctx, (asked, picked), prompt);
    Glass::new().depth(Depth::Floating).draw(ctx, card);
    let ring = Panel::default().border(ctx.styles.band_edge(Role::Attention));
    ring.draw(ctx, card);
    drawn::<CardPane>(ctx, app, ui, card);
    if asked.questions.get(picked).is_none() {
        let (sm, line) = (ctx.tokens.sm, ctx.cell.height);
        let command = band(card, sm + line, (card.h - sm * 2.0 - line).max(0.0));
        ctx.hit(command, Target::AskedCommand(asked.id.clone()));
    }
}

/// `groove · feat/x`: the session's first worktree, where an ask acts.
fn placed(app: &AppState) -> String {
    let first = app
        .session
        .selected()
        .and_then(|open| open.worktrees.first());
    first.map_or_else(String::new, |one| format!("{} · {}", one.repo, one.branch))
}

pub(crate) struct CardPane;

impl Pane for CardPane {
    type Blocks<'a> = Card;
    const SCROLLER: Scroller = Scroller::Asked;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Card>> {
        let (asked, picked) = first(app, ui)?;
        let place = placed(app);
        let card = Card {
            rows: rows::rows(asked, picked, &place, cols),
            revision: key_of((&asked.id, (picked, asked.questions.len()), &place)),
        };
        Some(Grid::kept(card, &ui.agent.asked.counted, cols).pinning(1))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.agent.asked.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.agent.asked.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.asked()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.asked_mut()
    }

    fn room(ctx: &mut Ctx, area: Rect) -> Rect {
        area.pad(Edges::xy(ctx.tokens.md, ctx.tokens.sm))
    }
}

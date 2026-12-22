//! The Overview mode: the session's head, its task, its plan, then its repos, on a grid.

use groove_controllers::AppState;
use groove_gfx::Rect;

use super::grid::{self, Grid, Overview};
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::{Pane, Place, drawn};
use crate::hit::{Hits, Scroller, Target, chat::Laid};
use crate::views::session::plan::Act;

pub mod aside;

/// The Overview as a pane of the grid.
pub(crate) struct OverviewPane;

impl Pane for OverviewPane {
    type Blocks<'a> = Overview<'a>;
    const SCROLLER: Scroller = Scroller::Overview;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Overview);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<'a>> {
        grid::of(app, ui, cols)
    }

    fn place(ui: &Ui) -> &Place {
        &ui.session.overview_ui.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.session.overview_ui.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.overview()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.overview_mut()
    }

    fn acts(_app: &AppState, _ui: &Ui) -> Vec<(char, Target)> {
        vec![('a', Target::Plan(Act::Add))]
    }

    fn marks(app: &AppState, ui: &Ui) -> Marks {
        Marks {
            drop: dropped(app, ui),
            ..Marks::default()
        }
    }
}

/// The step a carried step lands over, or under the last.
fn dropped(app: &AppState, ui: &Ui) -> Option<(Target, bool)> {
    let carried = matches!(ui.held, Some(crate::Held::Step { .. }));
    let at = ui.session.step_drop.filter(|_| carried)?;
    let steps = &app.session.selected()?.plan.steps;
    let (step, below) = match steps.get(at) {
        Some(one) => (one, false),
        None => (steps.last()?, true),
    };
    Some((Target::Plan(Act::Step(step.id)), below))
}

/// The Overview's rows in sight at the scroll, from the top of the pane.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    ctx.hit(area, Target::Overview);
    _ = drawn::<OverviewPane>(ctx, app, ui, area);
}

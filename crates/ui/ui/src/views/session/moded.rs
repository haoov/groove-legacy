//! The session: the mode in the middle, its sidebar at the right, and the command line at the
//! middle's foot.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};

use super::halves::cut;
use super::{Mode, View, agent_pane, header, manual};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::{Panel, split_rule};
use groove_ui_kit::widgets::{Side, Tab, tab_group};

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open) {
    let middle = under_bars(ctx);
    match ui.session.order() {
        None => one(ctx, (app, ui, open), (ui.session.view, middle)),
        Some(order) => halved(ctx, (app, ui, open), order, middle),
    }
    ctx.layer();
    let (aside, shown) = (ctx.app.layout.sidebar, !ui.session.folded);
    super::aside::draw(ctx, app, ui, open, (aside, shown));
    manual::draw(ctx, app, ui, open);
    if crate::views::rail::over(app, ui) {
        ctx.layer();
        crate::views::rail::windows(ctx, app, ui);
    }
}

/// The two halves, each drawn as its mode alone, the hairline between them, and a bar over
/// the half with the keys.
fn halved(
    ctx: &mut Ctx,
    (app, ui, open): (&AppState, &Ui, &Open),
    (first, second): (View, View),
    middle: Rect,
) {
    let Some(split) = ui.session.halves else {
        return;
    };
    let (top, rule, bottom) = cut(middle, &split, ctx.tokens.sm);
    for (mode, rect) in [(first, top), (second, bottom)] {
        ctx.hit(rect, Target::Half(mode));
        ctx.clipped(rect, |ctx| one(ctx, (app, ui, open), (mode, rect)));
        if mode == ui.session.view {
            let edged = [Spec::tall(ctx.tokens.hairline * 2.0), Spec::fill()];
            let [edge, _] = column_in(rect, edged);
            ctx.layer();
            Panel::default()
                .ground(ctx.styles.color(Role::Accent))
                .draw(ctx, edge);
        }
    }
    let held = matches!(ui.held, Some(crate::Held::HalfRule));
    let lit = held || matches!(ui.hover, Some(Target::HalfRule(_)));
    split_rule(ctx, rule, split.beside, lit);
    ctx.hit(rule, Target::HalfRule(split.beside));
}

/// One mode in `area`: the agent's own pane stands in it as it stands in the whole middle.
fn one(ctx: &mut Ctx, (app, ui, open): (&AppState, &Ui, &Open), (view, middle): (View, Rect)) {
    let kept = ctx.app.layout.agent;
    let below = (middle.bottom() - kept.bottom()).max(0.0);
    ctx.app.layout.agent = middle.pad(Edges {
        bottom: below,
        ..Edges::all(0.0)
    });
    ctx.app.cushion = below;
    ui.session.drawn.set(Some(view));
    let middle = match view.mode() {
        Mode::Change => strip(ctx, (app, open), (view, middle)),
        _ => middle,
    };
    match view {
        View::Agent => agent_pane::draw(ctx, app, ui),
        View::Overview => super::overview::moded::draw(ctx, app, ui, middle),
        View::Diff if ui.session.reviewing => {
            let gutter = Edges::xy(ctx.tokens.xl, ctx.tokens.sm);
            super::review::draw(ctx, app, ui, middle.pad(gutter))
        }
        View::Diff => super::diff::moded::draw(ctx, app, ui, middle),
        View::Files => super::diff::moded::file(ctx, app, ui, middle),
        View::Forge => super::mr::draw(ctx, app, ui, middle),
        View::Job => super::mr::job_pane(ctx, app, ui, middle),
        View::Kubernetes(_) => super::resources::moded::draw(ctx, app, ui, middle),
        View::Graphs => super::graphs::draw(ctx, app, ui, middle),
    }
    ui.session.drawn.set(None);
    ctx.app.cushion = 0.0;
    ctx.app.layout.agent = kept;
}

/// The middle run on down to the floor, under the drawer and the folded rail's heads.
pub(crate) fn under_bars(ctx: &Ctx) -> Rect {
    let layout = &ctx.app.layout;
    let pane = layout.agent;
    let floor = layout.manual.bottom().max(pane.bottom());
    pane.pad(Edges {
        bottom: pane.bottom() - floor,
        ..Edges::all(0.0)
    })
}

/// Change's views at the top of a pane, its mode lit, the worktree they follow at the right;
/// returns the room under them.
fn strip(ctx: &mut Ctx, (app, open): (&AppState, &Open), (view, middle): (View, Rect)) -> Rect {
    let tall = ctx.tokens.row + ctx.tokens.sm;
    let [line, rest] = column_in(middle, [Spec::tall(tall), Spec::fill()]);
    let mut room = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let offered = View::offered(app);
    let views: Vec<Tab<'static, Target>> = Mode::Change
        .views()
        .iter()
        .filter(|one| offered.contains(one))
        .map(|one| Tab::new(one.label(), Target::ViewTab(*one), *one == view))
        .collect();
    tab_group(ctx, &mut room, views, (Side::Left, ctx.tokens.sm));
    let wide = header::worktree_wide(ctx, open);
    if wide <= room.w {
        let [_, chip] = row_in(room, [Spec::fill(), Spec::wide(wide)]);
        header::worktree_of(ctx, chip, open);
    }
    rest
}

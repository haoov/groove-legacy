//! The session: the mode in the middle, its sidebar at the right, and the command line at the
//! middle's foot.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};

use super::{View, agent_pane, manual};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::panes::laid;
use groove_ui_kit::shape::split_rule;
use groove_ui_kit::widgets::{Depth, Pane};

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open) {
    let middle = ctx.app.layout.agent;
    match ui.session.is_split() {
        false => one(ctx, (app, ui, open), (ui.session.view, middle)),
        true => split(ctx, (app, ui, open), middle),
    }
    ctx.layer();
    if !ui.session.folded {
        super::aside::draw(ctx, app, ui, open, ctx.app.layout.sidebar);
    }
    manual::draw(ctx, app, ui, open);
}

/// Each pane drawn as its view alone, a gap between panes; a cut's rule lit while held.
fn split(ctx: &mut Ctx, (app, ui, open): (&AppState, &Ui, &Open), middle: Rect) {
    let laid = laid(&ui.session.panes, ui.session.view, middle, ctx.tokens.sm);
    for (mode, rect) in laid.panes {
        ctx.hit(rect, Target::Half(mode));
        ctx.clipped(rect, |ctx| one(ctx, (app, ui, open), (mode, rect)));
    }
    for (at, beside, rule, _) in laid.rules {
        let held = matches!(ui.held, Some(crate::Held::PaneRule(one, _)) if one == at);
        if held || ui.hover == Some(Target::PaneRule(at, beside)) {
            split_rule(ctx, rule, beside, true);
        }
        ctx.hit(rule, Target::PaneRule(at, beside));
    }
}

/// One view in its framed pane, its status line at the foot.
fn one(ctx: &mut Ctx, (app, ui, open): (&AppState, &Ui, &Open), (view, pane): (View, Rect)) {
    let kept = ctx.app.layout.agent;
    ui.session.drawn.set(Some(view));
    let focused = ui.focus == crate::Focus::Middle && view == ui.session.view;
    let mut paned = Pane::new().depth(Depth::Bare).edged(focused);
    if view == View::Ask {
        paned = paned.ringed(groove_ui_kit::base::style::Role::Attention);
    }
    let mut middle = paned.draw(ctx, pane).room;
    super::status::draw(ctx, &mut middle, (app, ui, open), view);
    ctx.app.layout.agent = middle;
    ctx.clipped(middle, |ctx| shown(ctx, (app, ui), (view, middle)));
    ui.session.drawn.set(None);
    ctx.app.layout.agent = kept;
}

fn shown(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), (view, middle): (View, Rect)) {
    match view {
        View::Agent => agent_pane::draw(ctx, app, ui),
        View::Overview => super::overview::moded::draw(ctx, app, ui, middle),
        View::Diff => super::diff::moded::draw(ctx, app, ui, middle),
        View::Files => super::diff::moded::file(ctx, app, ui, middle),
        View::Forge => super::mr::draw(ctx, app, ui, middle),
        View::Job => super::mr::job_pane(ctx, app, ui, middle),
        View::Kubernetes(_) => super::resources::moded::draw(ctx, app, ui, middle),
        View::Graphs => super::graphs::draw(ctx, app, ui, middle),
        View::Ask => {
            let gutter = Edges::xy(ctx.tokens.xl, ctx.tokens.sm);
            super::review::draw(ctx, app, ui, middle.pad(gutter))
        }
    }
}

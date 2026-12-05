//! The session: the bar of its title and tabs, the mode in the
//! middle, its sidebar at the right, and the terminals' drawer at the middle's foot.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};

use super::halves::cut;
use super::{Mode, agent_pane, header, manual};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::shape::{Panel, from_top, split_rule};
use groove_ui_kit::widgets::{Side, Tab, tab_group};

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open) {
    let middle = under_bars(ctx);
    let works = super::working::works(app, open);
    match ui.session.order() {
        None => one(ctx, (app, ui), (ui.session.mode, middle), works),
        Some(order) => halved(ctx, (app, ui), order, (middle, works)),
    }
    super::working::draw(ctx, app, open);
    ctx.layer();
    bar(ctx, app, ui, open);
    let (aside, shown) = (ctx.app.layout.sidebar, !ui.session.folded);
    super::aside::draw(ctx, app, ui, open, (aside, shown));
    manual::draw(ctx, app, ui, &open.session.id);
    if crate::views::rail::over(app, ui) {
        ctx.layer();
        crate::views::rail::windows(ctx, app, ui);
    }
}

/// The two halves, each drawn as its mode alone, the hairline between them, and a bar over
/// the half with the keys.
fn halved(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    (first, second): (Mode, Mode),
    (middle, works): (Rect, bool),
) {
    let Some(split) = ui.session.halves else {
        return;
    };
    let (top, rule, bottom) = cut(middle, &split, ctx.tokens.sm);
    for (mode, rect) in [(first, top), (second, bottom)] {
        ctx.hit(rect, Target::Half(mode));
        let footed = works && rect.bottom() >= middle.bottom();
        ctx.clipped(rect, |ctx| one(ctx, (app, ui), (mode, rect), footed));
        if mode == ui.session.mode {
            let mut room = rect;
            let edge = from_top(&mut room, ctx.tokens.hairline * 2.0, 0.0);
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
fn one(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), (mode, middle): (Mode, Rect), works: bool) {
    let kept = ctx.app.layout.agent;
    let below = (middle.bottom() - kept.bottom()).max(0.0);
    ctx.app.layout.agent = middle.pad(Edges {
        bottom: below,
        ..Edges::all(0.0)
    });
    ctx.app.cushion = below;
    if works {
        ctx.app.cushion += super::working::tall(ctx);
    }
    match mode {
        Mode::Agent => agent_pane::draw(ctx, app, ui),
        Mode::Overview => super::overview::moded::draw(ctx, app, ui, middle),
        Mode::Diff if ui.session.reviewing => {
            let gutter = Edges::xy(ctx.tokens.xl, ctx.tokens.sm);
            super::review::draw(ctx, app, ui, middle.pad(gutter))
        }
        Mode::Diff => super::diff::moded::draw(ctx, app, ui, middle),
        Mode::Files => super::diff::moded::file(ctx, app, ui, middle),
        Mode::Mr => super::mr::draw(ctx, app, ui, middle),
        Mode::Kubernetes => super::resources::moded::draw(ctx, app, ui, middle),
        Mode::Graphs => super::graphs::draw(ctx, app, ui, middle),
    }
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

/// The session's title at the left, its tabs at the right, the mode up held.
fn bar(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open) {
    let line = ctx.app.layout.top;
    let mut room = line;
    let tabs: Vec<Tab<'static, Target>> = Mode::offered(app)
        .into_iter()
        .map(|one| {
            Tab::new(one.label(), Target::ModeTab(one), ui.session.shows(one))
                .text(groove_ui_kit::widgets::Text::Body)
        })
        .collect();
    tab_group(ctx, &mut room, tabs, (Side::Right, ctx.tokens.md));
    let page = app
        .task
        .worked(&open.session)
        .and_then(|one| one.url.as_deref());
    let kept = header::worktree_wide(ctx, open).min(room.w / 2.0);
    let fixed = |width: f32| Spec::default().width(width);
    let [title, _] = row_in(room, [Spec::fill(), fixed(kept)]);
    let rest = header::titled_rest(
        ctx,
        title,
        (open, crate::about::about(app, open).mark()),
        page,
    );
    let [_, tail] = row_in(room, [fixed(rest.x - room.x), Spec::fill()]);
    header::worktree_of(ctx, tail, open);
}

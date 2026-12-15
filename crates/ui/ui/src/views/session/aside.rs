//! The sidebar, one for every mode: its pane, a head that folds it, the tab's body,
//! and one scrollbar over whatever the body scrolls.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::widgets::{Heading, Pane, flat_row, flowed, scrollbar, status_line};

use super::mr::aside as mr;
use super::{View, agent_pane, files, graphs, overview, resources};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Open, rect: Rect) {
    let focused = ui.focus == crate::Focus::Sidebar;
    let mut room = Pane::new().edged(focused).draw(ctx, rect).room;
    let foot = status_line(ctx, &mut room);
    let row = flat_row(ctx, foot, Target::AsideFold, false);
    head(ctx, (app, ui), open, row);
    body(ctx, (app, ui), open, room);
}

/// The head's words for the mode shown.
fn head(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), open: &Open, row: Rect) {
    match ui.session.view {
        View::Diff => files::moded::head(ctx, app, row),
        View::Kubernetes(_) if files::moded::drifting(app, ui) => files::moded::head(ctx, app, row),
        View::Files => files::moded::browsed::head(ctx, app, row),
        View::Kubernetes(_) => resources::moded::aside::head(ctx, app, row),
        View::Agent => Heading::new("agent").fold(true).draw(ctx, row),
        View::Forge | View::Job => Heading::new("mr").fold(true).draw(ctx, row),
        View::Graphs => graphs::aside::head(ctx, app, row),
        _ => Heading::new(crate::about::about(app, open).name())
            .fold(true)
            .draw(ctx, row),
    }
}

fn body(ctx: &mut Ctx, (app, ui): (&AppState, &Ui), open: &Open, room: Rect) {
    let changed = ui.session.view == View::Diff || files::moded::drifting(app, ui);
    let (which, body, extent) = match ui.session.view {
        _ if changed => {
            let (body, extent) = files::moded::body(ctx, app, ui, room);
            (Scroller::Files, body, extent)
        }
        View::Files => {
            let extent = files::moded::browsed::body(ctx, app, ui, room);
            (Scroller::Files, room, extent)
        }
        View::Kubernetes(_) => {
            let extent = resources::moded::aside::body(ctx, app, ui, room);
            (Scroller::Kinds, room, extent)
        }
        View::Agent => flow(ctx, ui, (room, room), |ctx, at| {
            agent_pane::aside::body(ctx, app, at);
        }),
        View::Forge | View::Job => flow(ctx, ui, (room, room), |ctx, at| {
            mr::body(ctx, (app, ui), at)
        }),
        View::Graphs => {
            let side = room.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
            flow(ctx, ui, (room, side), |ctx, at| {
                graphs::aside::body(ctx, (app, ui), open, at);
            })
        }
        _ => {
            let side = room.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
            flow(ctx, ui, (room, side), |ctx, at| {
                overview::moded::aside::body(ctx, app, open, at);
            })
        }
    };
    if let Some(track) = scrollbar(ctx, body, (ui.offset(which), extent)) {
        ctx.hit(track, Target::Thumb(which));
    }
}

/// A body that is not a list, laid in `inside` at the sidebar's own offset.
fn flow<'c>(
    ctx: &mut Ctx<'c>,
    ui: &Ui,
    (room, inside): (Rect, Rect),
    draw: impl FnOnce(&mut Ctx<'c>, &mut Rect),
) -> (Scroller, Rect, f32) {
    let extent = flowed(ctx, inside, ui.offset(Scroller::Aside), draw);
    ctx.app.hits.scrolls(Scroller::Aside, extent);
    (Scroller::Aside, room, extent)
}

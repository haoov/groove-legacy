//! The Overview's sidebar: the task's fields, the clusters the session holds.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, stack};

use super::super::{clusters, task};
use crate::ctx::Ctx;
use crate::views::session::cards;

pub fn body(ctx: &mut Ctx, app: &AppState, open: &Open, room: &mut Rect) {
    fields(ctx, app, open, room);
    held(ctx, app, open, room);
}

/// Each field the task has a value for, its name over the value's column.
fn fields(ctx: &mut Ctx, app: &AppState, open: &Open, room: &mut Rect) {
    let Some(one) = app.task.worked(&open.session) else {
        return;
    };
    let mut said = vec![("source", one.short_id.clone(), Role::Text)];
    said.extend(task::said(one, open.state.maintenance));
    for (name, value, role) in said {
        cards::field(ctx, room, (name, &value, role));
    }
}

/// The clusters the session holds, each context in its hue.
fn held(ctx: &mut Ctx, app: &AppState, open: &Open, room: &mut Rect) {
    let contexts = crate::views::session::resources::contexts(open);
    if !contexts.is_empty() {
        cards::heading(ctx, room, &format!("clusters · {}", contexts.len()));
    }
    let (lines, rest) = stack(*room, &vec![Spec::tall(ctx.tokens.row); contexts.len()]);
    for (context, line) in contexts.into_iter().zip(lines) {
        let hue = app.config.cluster(context).map(|one| one.hue);
        let on = open.clusters.iter().filter(|one| one.context == context);
        let names: Vec<Option<&str>> = on.map(|one| one.namespace.as_deref()).collect();
        clusters::draw(ctx, line, (context, hue), &names);
    }
    *room = rest;
}

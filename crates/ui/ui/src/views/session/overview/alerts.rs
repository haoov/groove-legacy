//! A maintenance task's alerts card: the firing alerts, the worst first.

mod row;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::{Alert, AlertSession};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::from_top;
use groove_ui_kit::text::{Label, rows, since};
use groove_ui_kit::widgets::{Button, Origin, cap};

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::cards::card;

pub(super) const KEY: &str = "alerts";

fn lines<'a>(app: &'a AppState, open: &'a Open) -> Vec<(&'a Alert, Option<&'a AlertSession>)> {
    let child = |key: &str| open.alerted.iter().find(|one| one.dedup_key == key);
    let firing = app.alert.firing.iter();
    firing.map(|one| (one, child(&one.dedup_key))).collect()
}

/// How tall the card stands `wide` across, its body only while `shown`.
pub(super) fn height(
    ctx: &mut Ctx,
    (app, open): (&AppState, &Open),
    unfolded: Option<&str>,
    (wide, shown): (f32, bool),
) -> f32 {
    let (bar, row, md) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.md);
    if !shown {
        return bar;
    }
    let all = lines(app, open);
    let said = said(app, all.is_empty()).map_or(0.0, |text| {
        let style = ctx.styles.body(Role::Muted);
        rows(ctx, text, &style, wide - md * 2.0 - md * 2.0) as f32 * ctx.tokens.line + md
    });
    let login = if app.alert.failed.is_some() { row } else { 0.0 };
    let tall: f32 = all
        .iter()
        .map(|(one, _)| row::height(ctx, one, unfolded, wide))
        .sum();
    bar + md + said + login + tall + md
}

pub(super) fn draw(
    ctx: &mut Ctx,
    (app, open): (&AppState, &Open),
    unfolded: Option<&str>,
    (rect, shown): (Rect, bool),
) {
    let (top, room) = card(ctx, rect, Origin::Forge, (KEY, shown));
    headed(ctx, app, top);
    if !shown {
        return;
    }
    let md = ctx.tokens.md;
    let mut room = room.pad(Edges::all(md));
    let all = lines(app, open);
    explained(ctx, app, &mut room, all.is_empty());
    for (one, child) in all {
        let tall = row::height(ctx, one, unfolded, rect.w);
        let line = from_top(&mut room, tall, 0.0);
        row::draw(ctx, app, line, (one, child, unfolded));
    }
}

/// `ALERTS`, how many fire and when they were read, then how many fire at each rank.
fn headed(ctx: &mut Ctx, app: &AppState, mut top: Rect) {
    let sm = ctx.tokens.sm;
    let [critical, on_call, warning, _] = app.alert.counts();
    for (count, word, role) in [
        (warning, "warning", Role::Warn),
        (on_call, "on call", Role::Attention),
        (critical, "critical", Role::Bad),
    ] {
        if count > 0 {
            let said = format!("{count} {word}");
            Label::new(&said, ctx.styles.small(role)).right(ctx, &mut top, sm);
        }
    }
    cap(ctx, &mut top, "alerts", Role::Attention);
    Label::new(&state(ctx, app), ctx.styles.log(Role::Faint)).draw(ctx, top);
}

/// How many fire and when the last read came back, or that it failed.
fn state(ctx: &Ctx, app: &AppState) -> String {
    let alert = &app.alert;
    let when = alert.read_at.map(|at| since(at.age_at(ctx.now)));
    match (when, &alert.failed) {
        (None, _) => "· not read yet".to_string(),
        (Some(when), Some(_)) => format!("· read failed {when} · retrying"),
        (Some(when), None) if alert.firing.is_empty() => {
            format!("· none firing · read {when}")
        }
        (Some(when), None) => format!(
            "· {} firing · incident.io · read {when}",
            alert.firing.len()
        ),
    }
}

/// Why the list is empty or stale, and the login when a read failed.
fn said(app: &AppState, empty: bool) -> Option<&str> {
    let alert = &app.alert;
    match (&alert.failed, alert.read_at) {
        (Some(why), _) => Some(why.as_str()),
        (None, None) => Some("Reading the Platform team's alerts from incident.io…"),
        (None, Some(_)) if empty => Some("Nothing fires for the Platform team."),
        _ => None,
    }
}

fn explained(ctx: &mut Ctx, app: &AppState, room: &mut Rect, empty: bool) {
    let Some(text) = said(app, empty) else {
        return;
    };
    let md = ctx.tokens.md;
    let role = if app.alert.failed.is_some() {
        Role::Warn
    } else {
        Role::Muted
    };
    let style = ctx.styles.body(role);
    let wide = room.w - md * 2.0;
    for line in groove_ui_kit::text::wrapped(ctx, text, &style, wide) {
        let at = from_top(room, ctx.tokens.line, 0.0);
        Label::new(&line, style).draw(ctx, at.pad(Edges::across(md, md)));
    }
    from_top(room, md, 0.0);
    if app.alert.failed.is_none() {
        return;
    }
    let mut line = from_top(room, ctx.tokens.row, 0.0).pad(Edges::across(md, md));
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Attention),
        ctx.styles.band_edge(Role::Attention),
    );
    Button::new("LOG IN", Target::SettingsIncLogin, Role::Attention, tint)
        .edged(edge)
        .left(ctx, &mut line, 0.0);
}

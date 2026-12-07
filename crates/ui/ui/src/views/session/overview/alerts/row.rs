//! One alert row of the card, and its unfolded description.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::{Alert, AlertSession};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{from_left, from_top};
use groove_ui_kit::text::{Label, ago, rows, since, wrapped};
use groove_ui_kit::widgets::{Badge, Button, flat_row};

use crate::ctx::Ctx;
use crate::hit::Target;

pub(super) fn height(ctx: &mut Ctx, alert: &Alert, unfolded: Option<&str>, wide: f32) -> f32 {
    let (row, line, md) = (ctx.tokens.row, ctx.tokens.line, ctx.tokens.md);
    let closed = row + line + md;
    if unfolded != Some(alert.dedup_key.as_str()) {
        return closed;
    }
    let style = ctx.styles.body(Role::Muted);
    let inner = inner(ctx, wide);
    let said = match alert.description.trim() {
        "" => 0,
        text => rows(ctx, text, &style, inner),
    };
    closed + said as f32 * line + row + md
}

/// The room the description wraps in, under the title's column.
fn inner(ctx: &mut Ctx, wide: f32) -> f32 {
    let pad = ctx.tokens.md * 2.0;
    wide - pad - pad - pad - priority_width(ctx)
}

fn priority_width(ctx: &mut Ctx) -> f32 {
    Badge::new("CRITICAL", Role::Bad).width(ctx) + ctx.tokens.md
}

pub(super) fn draw(
    ctx: &mut Ctx,
    app: &AppState,
    rect: Rect,
    (alert, child, unfolded): (&Alert, Option<&AlertSession>, Option<&str>),
) {
    let key = &alert.dedup_key;
    let open = unfolded == Some(key.as_str());
    flat_row(ctx, rect, Target::AlertRow(key.clone()), open);
    let (row, line, md) = (ctx.tokens.row, ctx.tokens.line, ctx.tokens.md);
    let mut room = rect.pad(Edges::xy(md, md / 2.0));
    let mut two = from_top(&mut room, row + line, 0.0);
    acts(ctx, app, &mut two, (key, child));
    let mut first = from_left(&mut two, priority_width(ctx), 0.0);
    let (word, role) = ranked(alert);
    let badge = from_top(&mut first, row, 0.0);
    Badge::new(&word, role).at(ctx, badge, badge.x);
    let title = from_top(&mut two, row, 0.0);
    Label::new(&alert.title, ctx.styles.label(Role::Text)).draw(ctx, title);
    let age = ago(alert.created_at.age_at(ctx.now));
    let mut meta = two;
    for (text, role) in [
        (alert.cluster.clone(), hue(app, alert.cluster.as_deref())),
        (alert.namespace.clone(), Role::Faint),
        (alert.environment.clone(), Role::Faint),
        (Some(age), Role::Ghost),
    ] {
        let Some(text) = text.filter(|one| !one.is_empty()) else {
            continue;
        };
        Label::new(&text, ctx.styles.log(role)).left(ctx, &mut meta, md);
    }
    if open {
        from_left(&mut room, priority_width(ctx), 0.0);
        unfolded_part(ctx, room, alert);
    }
}

/// The description, wrapped, then the alert's source and when it fired.
fn unfolded_part(ctx: &mut Ctx, mut room: Rect, alert: &Alert) {
    let style = ctx.styles.body(Role::Muted);
    let wide = room.w - ctx.tokens.md * 2.0;
    for text in wrapped(ctx, alert.description.trim(), &style, wide) {
        let at = from_top(&mut room, ctx.tokens.line, 0.0);
        Label::new(&text, style).draw(ctx, at);
    }
    let mut line = from_top(&mut room, ctx.tokens.row, 0.0);
    if let Some(url) = &alert.source_url {
        let host = url.split('/').nth(2).unwrap_or(url);
        let link = format!("{host} ↗");
        let at =
            Label::new(&link, ctx.styles.log(Role::Attention)).left(ctx, &mut line, ctx.tokens.lg);
        ctx.hit(at, Target::Link(url.clone()));
    }
    let fired = format!(
        "fired {} · dedup {}",
        since(alert.created_at.age_at(ctx.now)),
        alert.dedup_key
    );
    Label::new(&fired, ctx.styles.log(Role::Ghost)).draw(ctx, line);
}

/// The child's state and OPEN, or INVESTIGATE while the alert has no child.
fn acts(
    ctx: &mut Ctx,
    app: &AppState,
    room: &mut Rect,
    (key, child): (&str, Option<&AlertSession>),
) {
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let target = Target::Investigate(key.to_string());
    let Some(child) = child else {
        let (tint, edge) = (
            ctx.styles.band_tint(Role::Attention),
            ctx.styles.band_edge(Role::Attention),
        );
        Button::new("INVESTIGATE", target, Role::Attention, tint)
            .edged(edge)
            .right(ctx, room, md);
        return;
    };
    let edge = ctx.styles.panel_edge();
    let raised = ctx.styles.panel_head();
    Button::new("OPEN", target, Role::Muted, raised)
        .edged(edge)
        .right(ctx, room, sm);
    let (said, role) = match app.session.get(&child.session) {
        Some(open) => crate::views::rail::state_of(app, open),
        None => ("closed".to_string(), Role::Ghost),
    };
    Label::new(&said, ctx.styles.log(role)).right(ctx, room, md);
}

fn ranked(alert: &Alert) -> (String, Role) {
    let word = alert.priority.clone().unwrap_or_else(|| "alert".into());
    let role = match alert.rank() {
        0 => Role::Bad,
        1 => Role::Attention,
        2 => Role::Warn,
        _ => Role::Faint,
    };
    (word.to_uppercase(), role)
}

/// The cluster in the hue Settings gave it.
fn hue(app: &AppState, cluster: Option<&str>) -> Role {
    let found = cluster.and_then(|name| app.config.cluster(name));
    found.map_or(Role::Muted, |one| Role::Hue(one.hue))
}

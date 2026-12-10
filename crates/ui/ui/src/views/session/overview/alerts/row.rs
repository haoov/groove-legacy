//! One alert row of the card, and its unfolded description.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::{Alert, AlertSession};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in, stack};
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
    let room = rect.pad(Edges::xy(md, md / 2.0));
    let [mut two, room] = column_in(room, [Spec::tall(row + line), Spec::fill()]);
    acts(ctx, app, &mut two, (key, child));
    let [first, two] = row_in(two, [Spec::wide(priority_width(ctx)), Spec::fill()]);
    let (word, role) = ranked(alert);
    let [badge, _] = column_in(first, [Spec::tall(row), Spec::fill()]);
    Badge::new(&word, role).at(ctx, badge, badge.x);
    let [title, two] = column_in(two, [Spec::tall(row), Spec::fill()]);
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
        let [_, room] = row_in(room, [Spec::wide(priority_width(ctx)), Spec::fill()]);
        unfolded_part(ctx, room, alert);
    }
}

/// The description, wrapped, then the alert's source and when it fired.
fn unfolded_part(ctx: &mut Ctx, room: Rect, alert: &Alert) {
    let style = ctx.styles.body(Role::Muted);
    let wide = room.w - ctx.tokens.md * 2.0;
    let texts = wrapped(ctx, alert.description.trim(), &style, wide);
    let mut specs = vec![Spec::tall(ctx.tokens.line); texts.len()];
    specs.push(Spec::tall(ctx.tokens.row));
    let (mut laid, _) = stack(room, &specs);
    let mut line = laid.pop().unwrap_or_default();
    for (text, at) in texts.iter().zip(laid) {
        Label::new(text, style).draw(ctx, at);
    }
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

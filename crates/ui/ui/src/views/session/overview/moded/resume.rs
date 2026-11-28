//! The Resume card: where the session stands, as its agent last wrote it, tinted in the accent,
//! and the one button that asks the agent to write it again.

use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};
use groove_types::Resume;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, row_in};
use groove_ui_kit::shape::{Panel, from_top, hairline};
use groove_ui_kit::text::{Label, ago, rows, wrapped};
use groove_ui_kit::widgets::{Button, cap, flat_row, fold};

use crate::ctx::Ctx;
use crate::hit::Target;

/// The card's fold key.
pub(super) const KEY: &str = "resume";

/// `DONE`, `NEEDS YOU` and `NEXT`.
const COLUMNS: usize = 3;

const ASK: &str = "A click on RESUME asks the agent where the session stands.";

/// How tall the card stands `wide` across, its body only while `shown`.
pub(super) fn height(ctx: &mut Ctx, open: &Open, wide: f32, shown: bool) -> f32 {
    let (bar, row, line, md) = (
        ctx.tokens.bar,
        ctx.tokens.row,
        ctx.tokens.line,
        ctx.tokens.md,
    );
    if !shown {
        return bar;
    }
    let Some(resume) = &open.resume else {
        return bar + row + md * 2.0;
    };
    let inner = wide - md * 2.0;
    let style = ctx.styles.body(Role::Text);
    let summary = rows(ctx, &resume.summary, &style, inner) as f32;
    let columns = counted(ctx, resume, column(ctx, inner));
    bar + md + row + md * 2.0 + (summary + columns) * line
}

/// How wide each of the three columns stands in `inner`.
fn column(ctx: &Ctx, inner: f32) -> f32 {
    let gaps = ctx.tokens.lg * (COLUMNS - 1) as f32;
    ((inner - gaps) / COLUMNS as f32).max(0.0)
}

/// The lines the tallest of the three columns takes, its items wrapped `wide`; an empty list holds one.
fn counted(ctx: &mut Ctx, resume: &Resume, wide: f32) -> f32 {
    let style = ctx.styles.body(Role::Text);
    let mut tallest = 1;
    for list in [&resume.done, &resume.needs_you, &resume.next] {
        let lines: usize = list.iter().map(|one| rows(ctx, one, &style, wide)).sum();
        tallest = tallest.max(lines);
    }
    tallest as f32
}

pub(super) fn draw(ctx: &mut Ctx, open: &Open, rect: Rect, shown: bool) {
    let tint = ctx.styles.band_tint(Role::Accent);
    let panel = Panel::default().ground(tint);
    panel
        .border(ctx.styles.band_edge(Role::Accent))
        .draw(ctx, rect);
    let mut room = rect;
    let top = from_top(&mut room, ctx.tokens.bar, 0.0);
    headed(ctx, top, open, shown);
    if !shown {
        return;
    }
    let mut room = room.pad(Edges::all(ctx.tokens.md));
    match &open.resume {
        Some(resume) => body(ctx, room, resume),
        None => {
            let line = from_top(&mut room, ctx.tokens.row, 0.0);
            Label::new(ASK, ctx.styles.body(Role::Faint)).draw(ctx, line);
        }
    }
}

/// The head on a stronger tint: the fold, `RESUME`, when and from what it was written, the button.
fn headed(ctx: &mut Ctx, top: Rect, open: &Open, shown: bool) {
    Panel::default()
        .ground(ctx.styles.band_tint(Role::Accent))
        .draw(ctx, top);
    if shown {
        hairline(ctx, top, ctx.styles.band_edge(Role::Accent));
    }
    flat_row(ctx, top, Target::CardFold(KEY.to_string()), false);
    let (gap, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut room = top.pad(Edges::across(md, md));
    fold(ctx, &mut room, shown, Role::Faint);
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    let ask = Target::Resume(open.session.id.clone());
    let button = Button::new("RESUME", ask, Role::Accent, tint).edged(edge);
    button.right(ctx, &mut room, gap);
    if open.resuming {
        Label::new("writing…", ctx.styles.log(Role::Accent)).right(ctx, &mut room, md);
    }
    cap(ctx, &mut room, "resume", Role::Accent);
    if let Some(resume) = &open.resume {
        let said = written(ctx, resume);
        Label::new(&said, ctx.styles.log(Role::Ghost)).draw(ctx, room);
    }
}

/// `written by the agent · 2m ago · from 41 turns`, the turns only when they were counted.
fn written(ctx: &Ctx, resume: &Resume) -> String {
    let age = match ago(resume.written_at.age_at(ctx.now)).as_str() {
        "now" => "now".to_string(),
        one => format!("{one} ago"),
    };
    let turns = resume.turns.map(|one| format!(" · from {one} turns"));
    format!("written by the agent · {age}{}", turns.unwrap_or_default())
}

/// The summary, then `DONE`, `NEEDS YOU` and `NEXT` side by side.
fn body(ctx: &mut Ctx, mut room: Rect, resume: &Resume) {
    let (row, line, md) = (ctx.tokens.row, ctx.tokens.line, ctx.tokens.md);
    let style = ctx.styles.body(Role::Text);
    for one in wrapped(ctx, &resume.summary, &style, room.w) {
        let at = from_top(&mut room, line, 0.0);
        Label::new(&one, style).draw(ctx, at);
    }
    from_top(&mut room, md, 0.0);
    let tall = counted(ctx, resume, column(ctx, room.w));
    let three = from_top(&mut room, row + tall * line, 0.0);
    let gap = Spec::default().width(ctx.tokens.lg);
    let [done, _, waits, _, next] =
        row_in(three, [Spec::fill(), gap, Spec::fill(), gap, Spec::fill()]);
    listed(
        ctx,
        done,
        ("done", Role::Ghost),
        (&resume.done, Role::Faint),
    );
    let waiting = (resume.needs_you.as_slice(), Role::Attention);
    listed(ctx, waits, ("needs you", Role::Attention), waiting);
    listed(
        ctx,
        next,
        ("next", Role::Ghost),
        (&resume.next, Role::Muted),
    );
}

/// A section: its cap with its count, then each item wrapped to the column, or `nothing`.
fn listed(
    ctx: &mut Ctx,
    mut room: Rect,
    (name, head): (&str, Role),
    (items, role): (&[String], Role),
) {
    let mut top = from_top(&mut room, ctx.tokens.row, 0.0);
    let named = match items.len() {
        0 => name.to_string(),
        count => format!("{name} · {count}"),
    };
    cap(ctx, &mut top, &named, head);
    if items.is_empty() {
        let at = from_top(&mut room, ctx.tokens.line, 0.0);
        Label::new("nothing", ctx.styles.body(Role::Ghost)).draw(ctx, at);
    }
    let style = ctx.styles.body(role);
    for one in items {
        for part in wrapped(ctx, one, &style, room.w) {
            let at = from_top(&mut room, ctx.tokens.line, 0.0);
            Label::new(&part, style).draw(ctx, at);
        }
    }
}

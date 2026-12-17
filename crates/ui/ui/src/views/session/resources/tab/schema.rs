//! An object's SCHEMA view: its kind's fields as a foldable tree.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_types::SchemaField;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in, stack};
use groove_ui_kit::text::{Label, wrapped};
use groove_ui_kit::widgets::{fold, scrolled};

use super::super::opened::Opened;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

struct Shown<'a> {
    path: String,
    depth: usize,
    field: &'a SchemaField,
    said: Vec<String>,
}

pub(super) fn draw(ctx: &mut Ctx, rest: Rect, app: &AppState, tab: &Opened) {
    let body = rest.pad(Edges::all(ctx.tokens.md));
    let link = &tab.link;
    let Some(fields) = app.cluster.store.schema(&link.context, &link.kind) else {
        let [line, _] = column_in(body, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        Label::new(
            "Reading the kind's fields\u{2026}",
            ctx.styles.body(Role::Faint),
        )
        .draw(ctx, line);
        return;
    };
    let mut lines = Vec::new();
    walk(fields, ("", 0), tab, &mut lines);
    let style = ctx.styles.body(Role::Faint);
    for one in &mut lines {
        let wide = body.w - ctx.tokens.lg * (one.depth + 1) as f32;
        one.said = match one.field.description.is_empty() {
            true => Vec::new(),
            false => wrapped(ctx, &one.field.description, &style, wide),
        };
    }
    let (row, line, gap) = (ctx.tokens.row, ctx.tokens.line, ctx.tokens.sm);
    let tall = |one: &Shown| row + line * one.said.len() as f32 + gap;
    let extent = scrolled(
        ctx,
        body,
        tab.place.scroll,
        &lines,
        tall,
        |ctx, rect, one| drawn(ctx, rect, one, tab),
    );
    let whole: f32 = lines.iter().map(tall).sum::<f32>();
    ctx.app
        .hits
        .scrolls(Scroller::Resources, extent.max(whole - body.h));
}

pub fn folded_key(path: &str) -> String {
    format!("schema:{path}")
}

fn open(tab: &Opened, path: &str) -> bool {
    tab.toggled.get(&folded_key(path)).copied().unwrap_or(false)
}

fn walk<'a>(
    fields: &'a [SchemaField],
    (above, depth): (&str, usize),
    tab: &Opened,
    out: &mut Vec<Shown<'a>>,
) {
    for field in fields {
        let path = match above {
            "" => field.name.clone(),
            above => format!("{above}.{}", field.name),
        };
        let unfolded = open(tab, &path);
        out.push(Shown {
            path: path.clone(),
            depth,
            field,
            said: Vec::new(),
        });
        if unfolded {
            walk(&field.fields, (&path, depth + 1), tab, out);
        }
    }
}

fn drawn(ctx: &mut Ctx, rect: Rect, one: &Shown, tab: &Opened) {
    let indent = ctx.tokens.lg * one.depth as f32;
    let room = rect.pad(Edges::across(indent, 0.0));
    let [line, room] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    let [lead, mut line] = row_in(line, [Spec::wide(ctx.tokens.lg), Spec::fill()]);
    if !one.field.fields.is_empty() {
        let mut caret = lead;
        fold(ctx, &mut caret, open(tab, &one.path), Role::Ghost);
        ctx.hit(
            rect.pad(Edges::across(indent, 0.0)),
            Target::SchemaField(one.path.clone()),
        );
    }
    let gap = ctx.tokens.sm;
    Label::new(&one.field.name, ctx.styles.code(Role::Text)).left(ctx, &mut line, gap);
    Label::new(&one.field.ty, ctx.styles.code(Role::Accent)).left(ctx, &mut line, gap);
    if one.field.required {
        Label::new("required", ctx.styles.small(Role::Attention)).left(ctx, &mut line, gap);
    }
    let said = room.pad(Edges::across(ctx.tokens.lg, 0.0));
    let (laid, _) = stack(said, &vec![Spec::tall(ctx.tokens.line); one.said.len()]);
    for (text, at) in one.said.iter().zip(laid) {
        Label::new(text, ctx.styles.body(Role::Faint)).draw(ctx, at);
    }
}

//! The `?` popup: the keys of the region that has them, grouped, narrowed as one types.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in, stack};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Depth, Pane, cap, focus_ring, modal};

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::keymap::{Keymap, Line, listed};
use crate::{Region, Ui};

/// One row of a column: a group's name, or one of its keys.
enum Row<'a> {
    Group(&'static str),
    Key(&'a Line),
}

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, filter: &str) {
    let region = ui.region(app);
    let keymap = Keymap::of(app.config.config.as_ref());
    let lines = listed(region, &keymap, filter);
    let rows = rows_of(&lines);
    let (bar, row, md) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.md);
    let half = rows.len().div_ceil(2).max(1);
    let most = ctx.window.h - ctx.tokens.modal_top - ctx.tokens.xl;
    let height = (bar + row + md * 2.0 + row * half as f32).min(most);
    let pane = Pane::new()
        .depth(Depth::Floating)
        .head_tall(bar)
        .headed(true);
    let paned = modal(
        ctx,
        (ctx.tokens.palette, height),
        ctx.tokens.modal_top,
        pane,
    );
    ctx.hit(paned.rect, Target::Popup);
    focus_ring(ctx, paned.rect);
    let mut head = paned.head.unwrap_or_default().pad(Edges::across(md, md));
    cap(ctx, &mut head, "keys", Role::Accent);
    Label::new(word(region), ctx.styles.small(Role::Faint)).draw(ctx, head);
    let tall = |height: f32| Spec::default().height(height);
    let room = paned.room.pad(Edges::xy(md, md));
    let [typed, body] = column_in(room, [tall(row), Spec::fill()]);
    filtered(ctx, typed, filter);
    let columns: [Rect; 2] = row_in(body, [Spec::fill(), Spec::fill()]);
    let (first, second) = rows.split_at(half.min(rows.len()));
    for (column, rows) in columns.into_iter().zip([first, second]) {
        drawn(ctx, column, rows);
    }
}

/// What is typed to narrow the keys, or how to.
fn filtered(ctx: &mut Ctx, line: Rect, filter: &str) {
    let (said, role) = match filter.is_empty() {
        true => ("type to narrow", Role::Ghost),
        false => (filter, Role::Text),
    };
    Label::new(&format!("› {said}"), ctx.styles.code(role)).draw(ctx, line);
}

/// The groups in order, each name before its keys.
fn rows_of(lines: &[Line]) -> Vec<Row<'_>> {
    let mut rows = Vec::new();
    for line in lines {
        let last = rows.iter().rev().find_map(|one| match one {
            Row::Key(key) => Some(key.group),
            Row::Group(_) => None,
        });
        if last != Some(line.group) {
            rows.push(Row::Group(line.group));
        }
        rows.push(Row::Key(line));
    }
    rows
}

fn drawn(ctx: &mut Ctx, column: Rect, rows: &[Row]) {
    let specs = vec![Spec::tall(ctx.tokens.row); rows.len()];
    let (rects, _) = stack(column, &specs);
    let style = ctx.styles.code(Role::Accent);
    let keys = rows.iter().filter_map(|one| match one {
        Row::Key(line) => Some(ctx.measure(&line.keys, &style)),
        Row::Group(_) => None,
    });
    let keys = keys.fold(0.0, f32::max) + ctx.tokens.md;
    for (rect, row) in rects.into_iter().zip(rows) {
        match row {
            Row::Group(name) => {
                let name = name.to_uppercase();
                Label::new(&name, ctx.styles.label(Role::Faint)).draw(ctx, rect);
            }
            Row::Key(line) => {
                let [left, right] = row_in(rect, [Spec::wide(keys), Spec::fill()]);
                Label::new(&line.keys, ctx.styles.code(Role::Accent)).draw(ctx, left);
                Label::new(line.label, ctx.styles.body(Role::Muted)).draw(ctx, right);
            }
        }
    }
}

/// The region, as the popup's head names it.
fn word(region: Region) -> &'static str {
    match region {
        Region::Rail => "the rail",
        Region::Sidebar => "the sidebar",
        Region::Code => "the code",
        Region::Table => "the list",
        Region::Object => "the object",
        Region::Chat => "the conversation",
        Region::Forge => "the MR",
        Region::Overview => "the overview",
        Region::Reading => "the middle",
        Region::Terminal => "the terminal",
    }
}

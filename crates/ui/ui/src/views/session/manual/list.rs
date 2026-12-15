//! The terminals' list at the command line's right, while it holds more than one: a row a tab.

use groove_controllers::shell_service::Shells;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::{Spec, row_in, stack};
use groove_ui_kit::shape::side_rule;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, flat_row};

use crate::ctx::Ctx;
use crate::hit::Target;

/// The list at the right of `body`, the room under the head.
pub(super) fn draw(ctx: &mut Ctx, body: Rect, shells: &Shells) {
    let wide = ctx.app.layout.list.min(body.w);
    let [_, rect] = row_in(body, [Spec::fill(), Spec::wide(wide)]);
    side_rule(ctx, rect, rect.x, ctx.styles.panel_edge());
    let room = rect.pad(Edges::all(ctx.tokens.xs));
    let rows = vec![Spec::tall(ctx.tokens.row); shells.tabs.len()];
    let (cells, _) = stack(room, &rows);
    for (tab, cell) in shells.tabs.iter().zip(cells) {
        let up = shells.selected == Some(tab.id);
        row(ctx, cell, (name(shells, tab), tab.id), up);
    }
}

/// How tall the list stands with `tabs` rows; nothing while one tab alone needs no list.
pub(crate) fn list_tall(tokens: &Tokens, tabs: usize) -> f32 {
    match tabs {
        0 | 1 => 0.0,
        _ => tabs as f32 * tokens.row + tokens.xs * 2.0,
    }
}

/// One tab's row: its name, and the cross that ends its terminals.
fn row(ctx: &mut Ctx, rect: Rect, (name, id): (String, u64), up: bool) {
    let line = flat_row(ctx, rect, Target::ShellTab(id), up);
    let mut room = line.pad(Edges::across(ctx.tokens.sm, ctx.tokens.xs));
    let close = Button::icon(Mark::Close, 0, Target::ShellCloseTab(id), Role::Faint);
    close.right(ctx, &mut room, 0.0);
    let role = if up { Role::Text } else { Role::Muted };
    Label::new(&name, ctx.styles.code(role)).draw(ctx, room);
}

/// The tab's name, or the numbers of its terminals.
fn name(shells: &Shells, tab: &groove_controllers::shell_service::Tab) -> String {
    let numbers: Vec<String> = tab
        .panes
        .iter()
        .map(|pane| shells.number(pane.id).to_string())
        .collect();
    let term = || format!("term {}", numbers.join(" · "));
    tab.name.clone().unwrap_or_else(term)
}

//! A region's status line at its foot, and the tabs it holds.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::shape::from_bottom;
use crate::widgets::{Side, Tab, tab_group};

/// Takes a bar off the foot of `room` and grounds it; returns the line.
pub fn status_line<A: App>(ctx: &mut Ctx<'_, A>, room: &mut Rect) -> Rect {
    let line = from_bottom(room, ctx.tokens.bar, 0.0);
    ctx.quad(line, ctx.styles.glass_card());
    line
}

/// Tabs at the left of `room`, the unselected ones by first letter unless `whole`.
pub fn status_tabs<A: App>(
    ctx: &mut Ctx<'_, A>,
    room: &mut Rect,
    tabs: Vec<Tab<'_, A::Target>>,
    whole: bool,
) -> Rect {
    let tabs = tabs
        .into_iter()
        .map(|mut tab| {
            if !whole && !tab.selected {
                let first = tab.label.chars().next().map_or(0, char::len_utf8);
                tab.label = &tab.label[..first];
            }
            tab.tight()
        })
        .collect();
    tab_group(ctx, room, tabs, (Side::Left, ctx.tokens.md))
}

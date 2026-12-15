//! The row under a reply being typed: send and cancel.

use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::code::Block;
use groove_ui_kit::widgets::glass_hoverable;

use super::note::{bar, room};
use crate::components::cells::cells;
use crate::ctx::Ctx;
use crate::hit::{Composing, Target};

/// `send  cancel` under the reply's words, each word a click.
pub(super) fn composer(ctx: &mut Ctx, line: Rect, gutter: Block) {
    let row = room(ctx, line, gutter);
    let words = bar(ctx, row);
    let mut from = 0;
    for (word, asked) in [("send", Composing::Save), ("cancel", Composing::Cancel)] {
        let wide = word.chars().count();
        let slot = cells(ctx, words, (from, wide));
        from += wide + 2;
        glass_hoverable(ctx, slot, Target::Compose(asked));
        Label::new(word, ctx.styles.body(Role::Muted)).draw(ctx, slot);
    }
}

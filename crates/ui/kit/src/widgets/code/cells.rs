//! Where a column of a line stands, as its text measures.

use groove_gfx::TextStyle;

use super::Code;
use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;

/// How wide the first `column` columns are: ASCII by the advance, else as measured.
pub(super) fn upto<A: App>(
    ctx: &mut Ctx<'_, A>,
    text: &str,
    column: usize,
    style: &TextStyle,
) -> f32 {
    if text.is_ascii() {
        return column.min(text.len()) as f32 * ctx.cell.width;
    }
    let mut at = 0;
    let before: String = text
        .chars()
        .take_while(|ch| {
            let inside = at < column;
            at += unicode_width::UnicodeWidthChar::width(*ch).unwrap_or(0);
            inside
        })
        .collect();
    ctx.measure(&before, style)
}

/// How wide the line's text stands, as measured.
pub(super) fn end<A: App>(ctx: &mut Ctx<'_, A>, code: &Code<'_, A::Target>) -> f32 {
    ctx.measure(code.text, &ctx.styles.source(Role::Text))
}

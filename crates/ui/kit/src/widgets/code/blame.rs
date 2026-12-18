//! Who last changed a line, faint after its end.

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;
use crate::text::row;

/// Who last changed the line, faint `end` past the text's start; a click on it opens the commit.
pub(super) fn blamed<A: App>(
    ctx: &mut Ctx<'_, A>,
    (rect, room): (Rect, Rect),
    end: f32,
    (said, sha): (&str, Option<A::Target>),
) {
    let mut style = ctx.styles.source(Role::Text);
    style.color = ctx.styles.syntax(groove_types::Capture::Comment);
    let x = rect.x + end + ctx.measure("   ", &style);
    let width = ctx.measure(said, &style);
    let at = Rect::new(x, rect.y, width, rect.h);
    row(ctx, at, 0.0, said, style);
    let Some(sha) = sha else {
        return;
    };
    // The short sha is the last word of what the blame says.
    let before = said.rfind(' ').map_or(0, |space| space + 1);
    let from = (x + ctx.measure(&said[..before], &style)).max(room.x);
    let shown = Rect::new(
        from,
        rect.y,
        (at.right().min(room.right()) - from).max(0.0),
        rect.h,
    );
    if shown.w > 0.0 {
        ctx.hit(shown, sha);
    }
}

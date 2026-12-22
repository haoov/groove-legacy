//! How much of something is used, as a thin bar filled from the left.

use groove_gfx::{Align, Rect};

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;

/// `share` of a bar `xs` tall, centred down `rect`, filled in `role`'s colour.
pub fn meter<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, share: f32, role: Role) {
    let track = rect.align((rect.w, ctx.tokens.xs), Align::Start, Align::Center);
    ctx.quad(track, ctx.styles.line());
    let filled = track.w * share.clamp(0.0, 1.0);
    let fill = track.align((filled, track.h), Align::Start, Align::Center);
    ctx.quad(fill, ctx.styles.color(role));
}

/// A short track: its fill and a tick, each a part of the whole, in a role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bar {
    pub fill: Option<f32>,
    pub tick: Option<f32>,
    pub role: Role,
}

impl Bar {
    pub fn draw<A: App>(self, ctx: &mut Ctx<'_, A>, rect: Rect) {
        let thick = ctx.tokens.xs * 2.0;
        let track = rect.align((rect.w, thick), Align::Start, Align::Center);
        ctx.quad(track, ctx.styles.line());
        if let Some(fill) = self.fill {
            let filled = Rect {
                w: track.w * fill.clamp(0.0, 1.0),
                ..track
            };
            ctx.quad(filled, ctx.styles.color(self.role));
        }
        if let Some(tick) = self.tick {
            let x = track.x + track.w * tick.clamp(0.0, 1.0);
            let mark = Rect::new(
                x - ctx.tokens.hairline,
                track.y - thick / 2.0,
                ctx.tokens.hairline * 2.0,
                thick * 2.0,
            );
            ctx.quad(mark, ctx.styles.color(Role::Text));
        }
    }
}

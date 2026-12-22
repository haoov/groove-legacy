//! A feed line's whole entry, floating beside the rail while the pointer rests on the line.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::strip;
use groove_ui_kit::widgets::{Button, Piece, Said, popup};

use super::line::{act, age, said};
use super::runs::Item;
use crate::ctx::Ctx;
use crate::hit::Target;

/// What the popup shows, where, and what its copy button copies.
#[derive(Debug, Clone)]
pub(crate) struct Tip {
    at: (f32, f32),
    /// Over the rail's edge and the gap, the line's own target, for the pointer to cross.
    bridge: Rect,
    line: Target,
    said: Vec<Said>,
    copy: String,
}

/// The entry kept to draw over everything, while the pointer is on `line` or on its copy button.
pub(super) fn offer(ctx: &mut Ctx, line: Rect, target: &Target, (app, item): (&AppState, Item)) {
    let logged = said(app, item, true);
    let head = format!("{} \u{b7} {}", logged.code, act(item));
    let when = match age(item, ctx.now).as_str() {
        "now" => "now".to_string(),
        age => format!("{age} ago"),
    };
    let copy = format!("{head} \u{b7} {when}\n{}", logged.text);
    let on = ctx.hovered(target) || ctx.hovered(&Target::FeedCopy(copy.clone()));
    if !on {
        return;
    }
    let said = vec![
        Said::Head {
            word: head,
            note: when,
            role: logged.role,
        },
        Said::Gap,
        Said::Prose {
            pieces: vec![Piece {
                text: logged.text,
                code: false,
            }],
            role: Role::Text,
            mark: None,
        },
    ];
    let (gap, grab) = (ctx.tokens.sm, ctx.tokens.grab);
    let at = (line.right() + gap, line.y);
    let bridge = strip(line, line.w - grab, grab + gap);
    let line = target.clone();
    ctx.app.tip = Some(Tip {
        at,
        bridge,
        line,
        said,
        copy,
    });
}

/// The kept entry, on its own layer over the window, its copy button at its head's end.
pub(crate) fn draw(ctx: &mut Ctx) {
    let Some(tip) = ctx.app.tip.take() else {
        return;
    };
    let rect = popup(ctx, tip.at, &tip.said, Role::Faint);
    ctx.hit(tip.bridge, tip.line.clone());
    ctx.hit(rect, tip.line);
    let room = rect.pad(Edges::all(ctx.tokens.xs));
    let [mut head, _] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    let copy = Button::icon(Mark::Copy, 0, Target::FeedCopy(tip.copy), Role::Faint);
    copy.right(ctx, &mut head, 0.0);
}

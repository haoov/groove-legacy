//! A thread's parts: its first note, its replies with the user's own icons, its buttons or the
//! box being typed.

use groove_gfx::{Edges, Rect};
use groove_types::{MrThread, Timestamp};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::markdown::{height as prose_height, prose};
use groove_ui_kit::shape::strip;
use groove_ui_kit::text::{Label, ago};

use super::{Part, acts, rule, typed};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::Noting;

/// A reply: who wrote it and when, what it says, the user's own note, whether it is edited.
pub(super) struct Answer {
    pub who: String,
    pub at: Timestamp,
    pub body: String,
    pub own: Option<(String, String)>,
    pub editing: bool,
}

/// A thread's first note, its replies, then its buttons, or the box being typed.
pub(super) fn threaded(one: &MrThread, noting: Option<&Noting>) -> Vec<Part> {
    let draft = noting.filter(|draft| draft.thread == one.id);
    let edited = |note: &str| draft.is_some_and(|d| d.editing.as_deref() == Some(note));
    let mut notes = one.notes.iter();
    let first = notes.next().map(|note| match edited(&note.id) {
        true => Part::Editing,
        false => Part::Text(note.body.clone()),
    });
    let replies = notes.map(|n| {
        Part::Reply(Answer {
            who: n.author.clone(),
            at: n.created_at,
            body: n.body.clone(),
            own: n.mine.then(|| (one.id.clone(), n.id.clone())),
            editing: edited(&n.id),
        })
    });
    let acts = acts::offered(one);
    let under = match (draft.map(|d| d.editing.is_some()), acts.is_empty()) {
        (Some(false), _) => Some(Part::Typing),
        (Some(true), _) | (None, true) => None,
        (None, false) => Some(Part::Acts(acts)),
    };
    first.into_iter().chain(replies).chain(under).collect()
}

/// A reply on its own rule: who, when, the user's own icons, then its words or their box.
pub(super) fn replied(
    ctx: &mut Ctx,
    (room, visible): (Rect, Rect),
    (one, noting): (&Answer, Option<&Noting>),
    role: Role,
) -> Rect {
    let (row, md, sm) = (ctx.tokens.row, ctx.tokens.md, ctx.tokens.sm);
    let tall = match one.editing {
        true => sm + typed(ctx, noting),
        false => prose_height(ctx, &one.body, room.w - md, Role::Muted),
    };
    let [_, block, rest] = column_in(room, [Spec::tall(sm), Spec::tall(row + tall), Spec::fill()]);
    rule(ctx, strip(block, 0.0, ctx.tokens.hairline));
    let reply = block.pad(Edges {
        left: md,
        ..Edges::all(0.0)
    });
    let [mut top, reply] = column_in(reply, [Spec::tall(row), Spec::fill()]);
    let when = format!("replied · {}", ago(one.at.age_at(ctx.now)));
    Label::new(&one.who, ctx.styles.label(Role::Text)).left(ctx, &mut top, sm);
    Label::new(&when, ctx.styles.log(Role::Ghost)).left(ctx, &mut top, sm);
    if let Some((thread, note)) = &one.own {
        acts::owned(ctx, &mut top, (thread, note));
    }
    match (one.editing, noting) {
        (true, Some(draft)) => {
            let typing = [Spec::tall(sm), Spec::tall(typed(ctx, noting)), Spec::fill()];
            let [_, typing, _] = column_in(reply, typing);
            acts::typing(ctx, typing, draft);
        }
        _ => {
            let link = |url: &str| Target::Link(url.to_string());
            prose(ctx, (reply, visible), &one.body, role, link);
        }
    }
    rest
}

//! The rows that open something in the gutter: an item's head, a reply's, a finding's.

use groove_gfx::Rect;
use groove_types::{Finding, MrNote, Timestamp};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::{Label, ago};

use super::{WORDS, threaded};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::agent_pane::parts::{after, cell, cells, keys};
use crate::views::session::mr::activity::head::Head;
use crate::views::session::mr::grid::{INSET, Owner};

/// `■ who did what on what`, when at the right, faded once resolved.
pub(super) fn draw(ctx: &mut Ctx, line: Rect, (head, at): (&Head, Timestamp)) {
    mark(ctx, line, head.role);
    let fade = |role| if head.dim { Role::Ghost } else { role };
    let mut room = after(ctx, line, WORDS);
    let when = ago(at.age_at(ctx.now));
    Label::new(&when, ctx.styles.body(Role::Ghost)).right(ctx, &mut room, 0.0);
    let gap = cell(ctx);
    Label::new(&head.who, ctx.styles.label(fade(Role::Text))).left(ctx, &mut room, gap);
    Label::new(&head.verb, ctx.styles.body(fade(Role::Faint))).left(ctx, &mut room, gap);
    if let Some(target) = &head.target {
        Label::new(target, ctx.styles.body(fade(Role::Accent))).left(ctx, &mut room, gap);
    }
}

/// `└ who replied · when`, then `e edit  d delete` on the user's own.
pub(super) fn replied(ctx: &mut Ctx, line: Rect, (note, owner): (&MrNote, Owner)) {
    let gap = cell(ctx);
    let mut room = line;
    Label::new("└", ctx.styles.body(Role::Ghost)).left(ctx, &mut room, gap);
    Label::new(&note.author, ctx.styles.label(Role::Text)).left(ctx, &mut room, gap);
    let when = format!("replied · {}", ago(note.created_at.age_at(ctx.now)));
    Label::new(&when, ctx.styles.body(Role::Ghost)).left(ctx, &mut room, gap * 2.0);
    let Some((thread, at)) = threaded(owner) else {
        return;
    };
    let own: Vec<(char, &str, Target)> = crate::views::session::mr::grid::owned(thread, at)
        .into_iter()
        .map(|one| (one.key, one.word, Target::MrAct(one.act)))
        .collect();
    keys(ctx, room, &own);
}

/// `■ issue (blocking)  values.yaml:12`: its label in its colour, the line it is about.
pub(super) fn finding(ctx: &mut Ctx, line: Rect, one: &Finding) {
    let labelled = groove_types::labelled(&one.body);
    let role = labelled.as_ref().map_or(Role::Faint, |said| {
        crate::components::label_role(said.label)
    });
    mark(ctx, line, role);
    let mut room = after(ctx, line, WORDS);
    let gap = cell(ctx) * 2.0;
    if let Some(said) = labelled {
        let label = groove_types::Labelled::prefix(said.label, &said.decorations);
        let label = label.trim_end().trim_end_matches(':').to_string();
        Label::new(&label, ctx.styles.label(role)).left(ctx, &mut room, gap);
    }
    let place = format!("{}:{}", one.path, one.line);
    Label::new(&place, ctx.styles.body(Role::Accent)).left(ctx, &mut room, gap);
}

/// The `■` in the gutter, in `role`.
fn mark(ctx: &mut Ctx, line: Rect, role: Role) {
    let at = cells(ctx, line, (INSET, 1));
    Label::new("■", ctx.styles.body(role)).draw(ctx, at);
}

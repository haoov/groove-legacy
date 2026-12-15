//! A thread's own rows under its line, as FORGE draws them: its mark, its words, its keys.

use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, span};
use groove_ui_kit::text::{Label, ago, elide};
use groove_ui_kit::widgets::code::Block;
use groove_ui_kit::widgets::typed_line;

use super::super::{Acting, Header, Line, Noted, label_role};
use crate::components::cells::{after, cell, keys};
use crate::ctx::Ctx;
use crate::hit::{NoteButton, Target};

/// Where a thread's words start: past its mark and a blank.
const WORDS: usize = 2;

/// One row of a note: its head, or a line of its words.
pub(super) fn note(ctx: &mut Ctx, line: Rect, code: &Line<'_>, said: Noted<'_>, gutter: Block) {
    let row = room(ctx, line, gutter);
    if let Some(head) = said.head {
        return header(ctx, row, head, said.resolved);
    }
    let words = bar(ctx, row);
    let role = match said.resolved {
        true => Role::Ghost,
        false => Role::Text,
    };
    if let Some(prose) = said.prose {
        let link = |url: &str| Target::Link(url.to_string());
        return groove_ui_kit::markdown::thin_row(ctx, words, prose, role, &link);
    }
    if said.field.is_some() {
        Panel::default().ground(ctx.styles.well()).draw(ctx, words);
    }
    let style = ctx.styles.body(role);
    let text = elide(ctx, code.text, &style, words.w);
    typed_line(ctx, words, (&text, style), (code.caret, code.held));
}

/// `■ who  issue (blocking)  L12-14`, when at the right; a reply's `└ who replied · when`.
fn header(ctx: &mut Ctx, row: Rect, head: &Header, resolved: bool) {
    let fade = |role| if resolved { Role::Ghost } else { role };
    let gap = cell(ctx);
    let when = ago(head.at.age_at(ctx.now));
    if head.reply {
        let mut room = bar(ctx, row);
        Label::new("└", ctx.styles.body(Role::Ghost)).left(ctx, &mut room, gap);
        Label::new(&head.author, ctx.styles.label(fade(Role::Text))).left(ctx, &mut room, gap);
        let said = format!("replied · {when}");
        Label::new(&said, ctx.styles.body(Role::Ghost)).draw(ctx, room);
        return;
    }
    let labelled = head.label.as_ref().map(|(label, _)| label_role(label));
    let mark = if head.draft {
        Role::Accent
    } else {
        labelled.unwrap_or(Role::Faint)
    };
    Label::new("■", ctx.styles.body(fade(mark))).draw(ctx, row);
    let mut room = after(ctx, row, WORDS);
    Label::new(&when, ctx.styles.body(Role::Ghost)).right(ctx, &mut room, 0.0);
    Label::new(&head.author, ctx.styles.label(fade(Role::Text))).left(ctx, &mut room, gap);
    if let Some((label, decorations)) = head.label.as_ref() {
        let role = fade(label_role(label));
        Label::new(label, ctx.styles.label(role)).left(ctx, &mut room, gap);
        if !decorations.is_empty() {
            let said = format!("({})", decorations.join(", "));
            Label::new(&said, ctx.styles.body(Role::Faint)).left(ctx, &mut room, gap);
        }
    }
    if head.draft {
        let said = "drafted · not posted";
        Label::new(said, ctx.styles.body(Role::Accent)).left(ctx, &mut room, gap);
    }
    Label::new(&head.lines, ctx.styles.body(fade(Role::Accent))).draw(ctx, room);
}

/// `r reply  x resolve` under what a thread says; a draft's `r edit  x drop`.
pub(super) fn acts(ctx: &mut Ctx, line: Rect, acting: &Acting, gutter: Block) {
    let row = room(ctx, line, gutter);
    let words = bar(ctx, row);
    let draft = groove_types::drafted(&acting.thread).is_some();
    let (reply, resolve) = match draft {
        true => ("edit", "drop"),
        false => ("reply", NoteButton::Resolve.label(acting.resolved)),
    };
    let target = |button| Target::Note(acting.thread.clone(), button);
    let shown = [
        ('r', reply, target(NoteButton::Reply)),
        ('x', resolve, target(NoteButton::Resolve)),
    ];
    keys(ctx, words, &shown);
}

/// The row from the column the code starts on to short of the end.
pub(super) fn room(ctx: &mut Ctx, line: Rect, gutter: Block) -> Rect {
    let left = gutter.content(ctx, line);
    let right = line.right() - ctx.tokens.md;
    span(line, left, (right - left).max(0.0))
}

/// The thread's `│` in its mark's column; returns where its words stand.
pub(super) fn bar(ctx: &mut Ctx, row: Rect) -> Rect {
    Label::new("│", ctx.styles.body(Role::Ghost)).draw(ctx, row);
    after(ctx, row, WORDS)
}

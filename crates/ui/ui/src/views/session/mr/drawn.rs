//! One row of the MR's grid, drawn by what it shows.

use groove_gfx::Rect;
use groove_types::Timestamp;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::markdown;
use groove_ui_kit::shape::Panel;
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::{flat_row, typed_line};

use super::grid::{INSET, Line, MARK, Owner, Row, acts};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::Noting;
use crate::views::session::agent_pane::parts::{after, cells, cut, keys, read};

mod head;
pub(crate) mod section;

/// Where an item's words start: past the inset and the mark.
const WORDS: usize = INSET + MARK;

pub(super) fn draw(ctx: &mut Ctx, line: Rect, row: &Row) {
    if row.bar {
        let bar = cells(ctx, line, (INSET, 1));
        Label::new("│", ctx.styles.body(Role::Ghost)).draw(ctx, bar);
    }
    let inset = after(ctx, line, INSET);
    let words = after(ctx, line, WORDS);
    match &row.line {
        Line::Blank => {}
        Line::Section(one) => section::draw(ctx, line, *one),
        Line::Title(text) => cut(ctx, inset, text, Role::Text),
        Line::Words(text, role) => cut(ctx, inset, text, *role),
        Line::Prose(rows, at, role, from) => {
            let link = |url: &str| Target::Link(url.to_string());
            let room = after(ctx, line, *from);
            markdown::thin_row(ctx, room, &rows[*at], *role, &link);
        }
        Line::Head(head, at) => head::draw(ctx, line, (head, *at)),
        Line::Commit(sha, subject) => commit(ctx, line, (sha, subject)),
        Line::Fold => cut(ctx, words, "┊", Role::Ghost),
        Line::Reply(note) => head::replied(ctx, words, (note, row.owner)),
        Line::Resolved => cut(ctx, words, "resolved", Role::Ghost),
        Line::Acts => acted(ctx, line, row),
        Line::Typing(noting, at, from) => {
            let room = after(ctx, line, *from);
            typing(ctx, room, (noting, *at));
        }
        Line::Sub(text) => cut(ctx, inset, text, Role::Ghost),
        Line::Finding(one) => head::finding(ctx, line, one),
        Line::Drafted(at) => drafted(ctx, inset, *at),
    }
}

/// `1a2b3c4  feat: read the checks`, a click that opens the change.
fn commit(ctx: &mut Ctx, line: Rect, (sha, subject): (&str, &str)) {
    let room = after(ctx, line, WORDS);
    let mut room = flat_row(ctx, room, Target::Commit(sha.to_string()), false);
    let gap = crate::views::session::agent_pane::parts::cell(ctx) * 2.0;
    Label::new(sha, ctx.styles.body(Role::Ghost)).left(ctx, &mut room, gap);
    read(ctx, room, subject, Role::Text);
}

/// The keys the row's owner answers, under its words.
fn acted(ctx: &mut Ctx, line: Rect, row: &Row) {
    let from = if row.bar { WORDS } else { INSET };
    let shown: Vec<(char, &str, Target)> = acts(row.owner)
        .into_iter()
        .map(|one| (one.key, one.word, Target::MrAct(one.act)))
        .collect();
    let room = after(ctx, line, from);
    keys(ctx, room, &shown);
}

/// One line of the box being typed, on the sunk ground, its caret where it stands.
fn typing(ctx: &mut Ctx, line: Rect, (noting, at): (&Noting, usize)) {
    Panel::default().ground(ctx.styles.well()).draw(ctx, line);
    let text = noting.buffer.line(at).unwrap_or_default();
    let caret = noting.buffer.caret();
    let here = (caret.line == at).then_some(caret.column);
    let style = ctx.styles.body(Role::Text);
    typed_line(
        ctx,
        line,
        (text.trim_end_matches('\n'), style),
        (here, None),
    );
}

fn drafted(ctx: &mut Ctx, line: Rect, at: Timestamp) {
    let said = format!(
        "drafted by the agent · {} · not posted",
        ago(at.age_at(ctx.now))
    );
    cut(ctx, line, &said, Role::Ghost);
}

/// Whether the row's owner is a thread, for the keys on a reply's head.
pub(super) fn threaded(owner: Owner<'_>) -> Option<(&groove_types::MrThread, usize)> {
    match owner {
        Owner::Thread(thread, note) => Some((thread, note)),
        _ => None,
    }
}

//! The code's own moves in VISUAL, by the rows it draws, and `mib` `mab` on its folds.

use groove_controllers::workspace_service::Buffer;
use groove_controllers::{AppState, Command};
use groove_types::{Caret, Motion};
use groove_ui_kit::base::ctx::Metrics;

use super::texted::{anchored, chosen, letters};
use crate::editor::Editing;
use crate::hit::Hits;
use crate::keymap::{Normal, Piece};
use crate::views::session::diff::{blocks, line_at};
use crate::{Region, Ui};

/// What a VISUAL move down the code, or `mi` `ma` on a block, does; `None` for any other key.
pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let editing = Editing::keyed(app, ui)?;
    let buffer = editing.editor(app)?.buffer;
    let one = *buffer.selections().first()?;
    let (picked, rows) = match act {
        Normal::Object(inner, Piece::Block) => {
            (block(app, ui, buffer, (one.head.line, inner)), true)
        }
        _ => {
            let rows = ui.key_mode(app).visual()?;
            let head = headed(act, ui, app, seen, (buffer, one.head))?;
            (Some((anchored(one), head)), rows)
        }
    };
    let edits = picked.map_or_else(Vec::new, |one| chosen(buffer, one, rows));
    Some(edits.into_iter().map(|one| editing.edit(one)).collect())
}

/// Where `j k` and the page moves take the head, by the rows the code draws.
fn headed(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
    (buffer, head): (&Buffer, Caret),
) -> Option<Caret> {
    let times = ui.count.unwrap_or(1);
    match act {
        Normal::Down | Normal::Up => lined(app, ui, (act == Normal::Down, times), buffer),
        Normal::HalfDown | Normal::HalfUp => {
            let tall = super::rooms::room(ui, app, Region::Code, seen).h;
            let half = super::panes::halved(tall, seen.1.tokens().line);
            lined(app, ui, (act == Normal::HalfDown, half), buffer)
        }
        Normal::Top => Some(Caret::new(0, 0)),
        Normal::Bottom => Some(Caret::new(buffer.lines().saturating_sub(1), 0)),
        Normal::Sight(part) => {
            let row = crate::input::follow::sighted(ui, seen, part.share())?;
            let (_, line, _) = line_at(app, ui, ui.session.face(), row)?;
            Some(Caret::new(line, head.column))
        }
        _ => None,
    }
}

/// The head `count` shown lines down or up, on a letter of its line.
fn lined(app: &AppState, ui: &Ui, (down, count): (bool, usize), buffer: &Buffer) -> Option<Caret> {
    let Motion::To(to) = super::panes::away(app, ui, down, count)? else {
        return None;
    };
    let last = letters(buffer, to.line).len().saturating_sub(1);
    Some(Caret {
        column: to.column.min(last),
        ..to
    })
}

/// The innermost fold's lines around `line`: what it hides, or with its head and closing line.
fn block(
    app: &AppState,
    ui: &Ui,
    buffer: &Buffer,
    (line, inner): (usize, bool),
) -> Option<(Caret, Caret)> {
    let all = blocks::of(app, ui);
    let one = all
        .iter()
        .filter(|one| (one.start..=one.end).contains(&line))
        .min_by_key(|one| one.end - one.start)?;
    let closing = letters(buffer, one.end + 1);
    let closes = closing
        .iter()
        .find(|one| !one.is_whitespace())
        .is_some_and(|one| "}])".contains(*one));
    let (from, to) = match inner {
        true => (one.start + 1, one.end),
        false => (one.start, if closes { one.end + 1 } else { one.end }),
    };
    Some((Caret::new(from, 0), Caret::new(to, 0)))
}

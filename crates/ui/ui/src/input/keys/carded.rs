//! The keys on the card of an agent's question: `j` and `k` hold an option, enter picks it.

use groove_controllers::{AppState, Command};

use super::super::Key;
use crate::Ui;
use crate::grid::Pane;
use crate::hit::{Answering, Hits, Target};
use crate::views::session::agent_pane::asked::{CardPane, first};

/// What `key` does on the card while its ask stands on a question; `None` when it does nothing.
pub(super) fn walked(key: Key, ui: &mut Ui, app: &AppState, hits: &Hits) -> Option<Vec<Command>> {
    let (asked, picked) = first(app, ui)?;
    asked.questions.get(picked)?;
    let down = match key {
        Key::Char('j') | Key::Down => true,
        Key::Char('k') | Key::Up => false,
        Key::Enter => return picked_held(ui, app, hits),
        _ => return None,
    };
    ui.agent.card_on(&asked.id);
    let grid = CardPane::grid(app, ui, CardPane::laid(hits).cols)?;
    let options: Vec<usize> = (0..grid.len())
        .filter(|row| grid.line(*row).is_some_and(|(one, _)| is_option(one)))
        .collect();
    let now = CardPane::held(app, ui).and_then(|key| grid.find(key));
    let to = match (now, down) {
        (None, true) => options.first(),
        (None, false) => options.last(),
        (Some(at), true) => options.iter().find(|one| **one > at).or(options.last()),
        (Some(at), false) => options
            .iter()
            .rev()
            .find(|one| **one < at)
            .or(options.first()),
    };
    let held = to.and_then(|row| grid.key_at(*row));
    drop(grid);
    ui.agent.asked.place.held = held;
    Some(Vec::new())
}

/// The option held picked; `None` with none held.
fn picked_held(ui: &mut Ui, app: &AppState, hits: &Hits) -> Option<Vec<Command>> {
    let grid = CardPane::grid(app, ui, CardPane::laid(hits).cols)?;
    let at = grid.find(CardPane::held(app, ui)?)?;
    let target = grid.line(at)?.0.target.clone();
    drop(grid);
    match target? {
        Target::Answer(id, button) => Some(crate::input::answer::answered(ui, app, (&id, button))),
        _ => None,
    }
}

/// An option's first row: it picks, and heads its rows.
fn is_option(row: &crate::grid::Row) -> bool {
    let picks = matches!(&row.target, Some(Target::Answer(_, Answering::Pick(_))));
    picks && !row.joined
}

//! NORMAL in the conversation: the grid's own keys on its pane, a proposal's keys on its rows.

use groove_controllers::{AppState, Command};
use groove_types::Timestamp;
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::Hits;
use crate::keymap::Normal;
use crate::views::grid::{Pane, Sight};
use crate::views::session::agent_pane::chat::ChatPane;
use crate::views::session::agent_pane::proposed::ProposedAct;

pub(super) fn acted(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    let act = match act {
        Normal::Proposal(ProposedAct::Run) => Normal::Act('r'),
        Normal::Proposal(ProposedAct::Edit) => Normal::Act('e'),
        Normal::Proposal(ProposedAct::Drop) => Normal::Act('d'),
        other => other,
    };
    super::grid::keyed::<ChatPane>(act, ui, app, seen)
}

/// The block `id` opened or folded under its head, the rows over it kept where they stand.
pub(crate) fn toggled(ui: &mut Ui, app: &AppState, (hits, metrics): (&Hits, Metrics), id: &str) {
    let rows = |ui: &Ui| {
        let at = (hits.chat().cols, Timestamp::default());
        ChatPane::grid(app, ui, at).map_or(0, |grid| grid.len())
    };
    let sight = |rows: usize| Sight {
        rows,
        line: metrics.tokens().line,
        room: hits.chat().room.h,
        foot: true,
        pinned: 0,
    };
    let before = rows(ui);
    let scroll = ui.agent.place.scroll.min(sight(before).extent());
    let opened = &mut ui.agent.opened;
    match opened.iter().position(|one| one == id) {
        Some(at) => _ = opened.remove(at),
        None => opened.push(id.to_string()),
    }
    let after = sight(rows(ui));
    let grown = after.rows as f32 - before as f32;
    ui.agent.place.scroll = (scroll + grown * after.line).clamp(0.0, after.extent());
}

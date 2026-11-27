//! The board's panel: how it opens and closes, and what a press, a drag and a menu do on it.

use groove_controllers::{AppState, Command, delivery, session, task};
use groove_types::SessionId;

use crate::columns::{Columns, hold};
use crate::hit::{Hits, Target};
use crate::views::board::{self, Item, Offered};
use crate::{Held, Of, Overlay, Ui};
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::tokens::CLICK_SLOP;

/// The panel opened over the session, its lists read again, or closed when it stands open.
pub(crate) fn toggled(ui: &mut Ui) -> Vec<Command> {
    if ui.board.open {
        ui.board.open = false;
        return Vec::new();
    }
    ui.board.open = true;
    ui.board.selected = None;
    if !matches!(ui.overlay, Some(Overlay::Palette(_))) {
        ui.overlay = None;
    }
    reads()
}

/// What the board stands on, read again whenever it is opened.
pub(crate) fn reads() -> Vec<Command> {
    vec![
        Command::Session(session::Command::List),
        Command::Task(task::Command::Load),
        Command::Delivery(delivery::Command::ReviewQueue),
        Command::Agent(groove_controllers::agent::Command::ListSkills),
    ]
}

/// Whether a click on `target` stands inside the panel.
pub(super) fn inside(target: &Option<Target>) -> bool {
    matches!(
        target,
        Some(
            Target::BoardPanel
                | Target::BoardList(_)
                | Target::BoardRow(_)
                | Target::BoardSort(_)
                | Target::BoardEdge(_)
                | Target::BoardFind
        )
    )
}

/// What a click on one of the board's own targets does, if it is one.
pub(super) fn acted(target: &Target, ui: &mut Ui) -> Option<Vec<Command>> {
    if target == &Target::NewExplorer {
        return Some(explorer());
    }
    let board = &mut ui.board;
    match target {
        Target::BoardPanel => {}
        Target::BoardList(list) => board.show(*list),
        Target::BoardSort(column) => board.clicked(*column),
        Target::BoardFind => {
            board.find.get_or_insert_with(board::Find::default).typing = true;
        }
        _ => return None,
    }
    Some(Vec::new())
}

/// A press on a column's edge holds it, at the width its header was drawn.
pub(super) fn held(ui: &mut Ui, hits: &Hits, (at, x): (usize, f32)) -> Vec<Command> {
    let list = ui.board.list;
    let header = hits.rect_of(&Target::BoardSort(at));
    if let (Some(label), Some(header)) = (board::label(list, at), header) {
        hold(ui, Columns::Board(list), label.to_string(), (x, header.w));
    }
    Vec::new()
}

/// A new explorer, which is how a task is started from nothing.
fn explorer() -> Vec<Command> {
    vec![Command::Session(session::Command::OpenExplorer {
        title: None,
    })]
}

/// A session picked, wherever it was picked from.
pub(super) fn opened_session(session: SessionId) -> Vec<Command> {
    vec![Command::Session(session::Command::Open { session })]
}

/// A press on a row selects it: Up next's is taken hold of, any other acts, ctrl keeping the panel.
pub(super) fn pressed(
    at: usize,
    (y, ctrl): (f32, bool),
    ui: &mut Ui,
    app: &AppState,
) -> Vec<Command> {
    ui.board.selected = Some(at);
    let items = board::items(app, ui);
    match items.get(at) {
        Some(Item::Next(..)) if ui.board.sort().is_some() => Vec::new(),
        Some(Item::Next(one, _)) => {
            ui.held = Some(Held::Task {
                id: one.external_id.clone(),
                from: y,
            });
            ui.board.drop = None;
            Vec::new()
        }
        Some(item) => {
            let went = board::went(*item, ctrl);
            offered(ui, Some(went))
        }
        None => Vec::new(),
    }
}

/// Enter on the row selected: what a click does, ctrl keeping the panel.
pub(in crate::input) fn went(ui: &mut Ui, app: &AppState, keep: bool) -> Vec<Command> {
    let items = board::items(app, ui);
    let Some(item) = ui.board.selected.and_then(|at| items.get(at)) else {
        return Vec::new();
    };
    let went = board::went(*item, keep);
    offered(ui, Some(went))
}

/// A line of a row's menu, or Enter's: its commands, the panel closed unless it stays.
pub(super) fn offered(ui: &mut Ui, offered: Option<Offered>) -> Vec<Command> {
    let Some(offered) = offered else {
        return Vec::new();
    };
    if !offered.keep {
        ui.board.open = false;
    }
    offered.commands
}

/// The menu of row `at`, which it selects.
pub(super) fn menu(ui: &mut Ui, app: &AppState, at: usize) -> Option<Of> {
    let items = board::items(app, ui);
    let item = items.get(at)?;
    let rows = board::menu(app, *item);
    ui.board.selected = Some(at);
    Some(Of::Board(rows))
}

/// The carried task lands between the rows nearest the pointer, once it has left the press.
pub(super) fn carried(y: f32, ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) {
    let Some(Held::Task { from, .. }) = &ui.held else {
        return;
    };
    if ui.board.drop.is_none() && (y - *from).abs() <= CLICK_SLOP * metrics.scale {
        return;
    }
    let count = board::items(app, ui).len();
    let edges = (0..count).filter_map(|at| {
        let row = hits.rect_of(&Target::BoardRow(at))?;
        Some([(at, row.y), (at + 1, row.bottom())])
    });
    let nearest = edges
        .flatten()
        .min_by(|(_, one), (_, two)| (one - y).abs().total_cmp(&(two - y).abs()));
    ui.board.drop = nearest.map(|(at, _)| at);
}

/// The drag let go: the plan takes the task where it landed.
pub fn dropped(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(at) = ui.board.drop.take() else {
        return Vec::new();
    };
    let Some(external_id) = ui.carried().cloned() else {
        return Vec::new();
    };
    let items = board::items(app, ui);
    let before = items.get(at).and_then(|item| match item {
        Item::Next(one, _) => Some(one.external_id.clone()),
        _ => None,
    });
    if before.as_ref() == Some(&external_id) {
        return Vec::new();
    }
    let landing = task::Landing {
        external_id,
        before,
    };
    vec![Command::Task(task::Command::Plan(landing))]
}

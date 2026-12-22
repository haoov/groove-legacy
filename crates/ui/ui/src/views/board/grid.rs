//! The board's list as a pane of the grid: its lists and its header pinned, then a row an item.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;

use super::rows::{Item, count, items};
use super::{List, columns};
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::{Blocks, Choice, Field, Grid, Pane, Place, Row, Table, key_of};
use crate::hit::{Hits, Scroller, Target, chat::Laid};

pub(crate) struct BoardPane;

/// The pinned block's key.
const HEAD: u64 = 0x4845_4144;

/// The items listed, and what lays their rows out.
pub(crate) struct Listed<'a> {
    head: [Row<'static>; 2],
    items: Vec<Item<'a>>,
    table: Rc<Table>,
    /// Why no row shows.
    empty: Option<&'static str>,
    revision: u64,
}

impl Blocks for Listed<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        1 + self.items.len().max(usize::from(self.empty.is_some()))
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        if at == 0 {
            return self.head.to_vec();
        }
        let Some(item) = self.items.get(at - 1) else {
            let said = self.empty.unwrap_or_default();
            return vec![Field::state(said, Role::Faint).row()];
        };
        let mut row = self.table.row(columns::cells(*item));
        row.target = Some(Target::BoardRow(at - 1));
        vec![row]
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(if at == 0 { 2 } else { 1 })
    }

    fn key(&self, at: usize) -> u64 {
        match at.checked_sub(1).and_then(|at| self.items.get(at)) {
            Some(item) => key(item),
            None if at == 0 => HEAD,
            None => at as u64,
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// What an item stands for, kept while the rows around it move.
pub(crate) fn key(item: &Item) -> u64 {
    match item {
        Item::Next(task, _) => key_of(&task.external_id),
        Item::Review(mr) => key_of((&mr.project, mr.iid)),
    }
}

/// The item held, by its place in the list.
pub(crate) fn selected(app: &AppState, ui: &Ui) -> Option<usize> {
    let (held, _, _) = ui.board.place.held?;
    items(app, ui).iter().position(|one| key(one) == held)
}

/// Holds item `at` of the list.
pub(crate) fn hold(app: &AppState, ui: &mut Ui, at: usize) {
    let held = items(app, ui).get(at).map(key);
    ui.board.place.held = held.map(|one| (one, 0, 0));
}

/// `UP NEXT 8`, `REVIEW 5`: one choice a list, `h` and `l` between them.
fn lists(app: &AppState, ui: &Ui) -> Row<'static> {
    let choice = |one: &List| {
        let label = format!("{} {}", one.name(), count(app, *one));
        Choice::new(label, *one == ui.board.list, Target::BoardList(*one))
    };
    Field::Choice(List::ALL.iter().map(choice).collect()).row()
}

/// The stamps of what the rows read.
fn revision(app: &AppState, ui: &Ui) -> u64 {
    let board = &ui.board;
    let held = (
        board.find.stamp(),
        board.sorts.stamp(),
        board.widths.stamp(),
    );
    let opens: Vec<u64> = app.session.open.iter().map(|one| one.stamp()).collect();
    let read = (
        app.task.tasks.stamp(),
        app.task.plan.stamp(),
        app.session.living.stamp(),
        app.delivery.reviews.stamp(),
    );
    key_of((board.list, held, read, opens))
}

impl Pane for BoardPane {
    type Blocks<'a> = Listed<'a>;
    const SCROLLER: Scroller = Scroller::Board;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Listed<'a>>> {
        let board = &ui.board;
        let stamp = key_of((board.list, board.widths.stamp()));
        let dragged = board.widths.get(&board.list);
        let table = board
            .table
            .of((stamp, cols), || columns::table(board.list, dragged, cols));
        let sort = |table: &Table| {
            let header = |at: usize, _: &str| (Target::BoardSort(at), Target::BoardEdge(at));
            table.header(board.sort(), &header)
        };
        let items = items(app, ui);
        let empty = match board.query().is_empty() {
            true => "nothing here",
            false => "no match",
        };
        let listed = Listed {
            head: [lists(app, ui), sort(&table)],
            empty: items.is_empty().then_some(empty),
            items,
            table,
            revision: revision(app, ui),
        };
        Some(Grid::kept(listed, &board.counted, cols).pinning(2))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.board.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.board.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.board()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.board_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }

    fn marks(app: &AppState, ui: &Ui) -> Marks {
        let at = ui.board.drop.filter(|_| ui.carried().is_some());
        let count = items(app, ui).len();
        let drop = at.filter(|_| count > 0).map(|at| match at < count {
            true => (Target::BoardRow(at), false),
            false => (Target::BoardRow(count - 1), true),
        });
        Marks {
            drop,
            ..Marks::default()
        }
    }
}

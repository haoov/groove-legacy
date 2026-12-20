//! The drawer's terminal as a pane of the grid.

use groove_controllers::AppState;
use groove_controllers::shell_service::Shape;
use groove_gfx::{Edges, Rect};

use super::lines::Lines;
use crate::ctx::Ctx;
use crate::grid::overlay::{Cells, Marks};
use crate::grid::{Grid, Pane, Place, RowKey};
use crate::hit::{Hits, Scroller, chat::Laid};
use crate::{KeyMode, Ui};

pub(crate) struct TerminalPane;

impl Pane for TerminalPane {
    type Blocks<'a> = Lines<'a>;
    const SCROLLER: Scroller = Scroller::Terminal;
    const ENDED: bool = true;
    const CURSOR: Option<crate::Region> = Some(crate::Region::Terminal);

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Lines<'a>>> {
        let shell = app.shell.shell(app.session.selected.as_ref()?)?;
        let lines = Lines::of(app, shell, ui.prompting());
        Some(Grid::kept(lines, &ui.session.grids.counted, cols))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.session.grids.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.session.grids.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.terminal()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.terminal_mut()
    }

    fn room(ctx: &mut Ctx, area: Rect) -> Rect {
        area.pad(Edges::all(ctx.tokens.sm))
    }

    fn marks(app: &AppState, ui: &Ui) -> Marks {
        let shell = app
            .session
            .selected
            .as_ref()
            .and_then(|one| app.shell.shell(one));
        let Some(lines) = shell.map(|one| Lines::of(app, one, ui.prompting())) else {
            return Marks::default();
        };
        let Some(shape) = &lines.shape else {
            return Marks::default();
        };
        let solid = ui.on_terminal() && ui.key_mode(app) == KeyMode::Insert;
        Marks {
            cells: cells(shape, lines.banded(), solid),
            ..Marks::default()
        }
    }
}

/// The cursor and the selection, each on the key of the row it stands on.
fn cells(shape: &Shape, banded: Option<usize>, solid: bool) -> Cells {
    let key = |row: usize| keyed(shape, row, banded);
    Cells {
        cursor: shape.cursor.map(|(col, row)| (key(row), col, solid)),
        block: None,
        selected: shape
            .selected
            .iter()
            .map(|one| (key(one.row), (one.from, one.to)))
            .collect(),
    }
}

/// The key of the terminal's row `row`: its line in the output, or in the prompt under Groove's row.
pub(crate) fn keyed(shape: &Shape, row: usize, banded: Option<usize>) -> RowKey {
    let line = shape.shed + row as u64;
    match banded {
        Some(from) if row >= from => (super::lines::PROMPT, line, 0),
        _ => (super::lines::OUTPUT, line, 0),
    }
}

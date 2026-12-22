use groove_gfx::{Cell, CellGrid, CellSize, Color, Rect, WIDE_SPACER};
use groove_types::{Rgb, Screen, ScreenCell, Selected};

use crate::base::ctx::{App, Ctx};

/// A terminal screen at `origin`, clipped to `rect`; its cursor solid only while `focused`.
pub fn screen<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    origin: (f32, f32),
    (screen, focused): (&Screen, bool),
) {
    drawn(ctx, rect, origin, (screen, focused.then_some(None)));
}

/// The screen; `solid` holds the focused cursor's ground, `None` inside it for its own colours swapped.
fn drawn<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    origin: (f32, f32),
    (screen, solid_in): (&Screen, Option<Option<Color>>),
) {
    let cell = ctx.cell;
    let ground = ctx.styles.deep();
    let mut grid = cells_of(screen, origin, (ctx.tokens.text, cell));
    let cursor = cursor_of(screen);
    let focused = solid_in.is_some();
    match (solid_in, cursor) {
        (Some(None), Some(at)) => solid(&mut grid, at, ground),
        (Some(Some(accent)), Some(at)) => lit(&mut grid, at, (accent, ground)),
        _ => {}
    }
    let held = ctx.styles.selection();
    ctx.clipped(rect, |ctx| {
        for one in &screen.selected {
            ctx.quad(selected(one, origin, cell), held);
        }
        ctx.grid(grid);
        if !focused && let Some((col, row)) = cursor {
            let x = origin.0 + col as f32 * cell.width;
            let y = origin.1 + row as f32 * cell.height;
            let caret = ctx.styles.caret();
            ctx.border(Rect::new(x, y, cell.width, cell.height), caret);
        }
    });
}

/// One row of a terminal's cells at `at`; its selected columns, and its cursor solid or outlined.
#[derive(Debug, Clone)]
pub struct CellRow {
    pub at: (f32, f32),
    pub cells: Vec<ScreenCell>,
    pub selected: Option<(usize, usize)>,
    pub cursor: Option<(usize, bool)>,
    /// What a search found, the hit it stands on `true`.
    pub found: Vec<((usize, usize), bool)>,
}

/// Rows of cells clipped to `rect`, each painted as a terminal paints its own.
pub fn cell_rows<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, rows: &[CellRow]) {
    let (cell, ground, held) = (ctx.cell, ctx.styles.deep(), ctx.styles.selection());
    ctx.clipped(rect, |ctx| {
        for row in rows {
            let mut grid = CellGrid::new(
                row.at.0,
                row.at.1,
                row.cells.len(),
                1,
                ctx.tokens.text,
                cell,
            );
            for (i, one) in row.cells.iter().enumerate() {
                grid.cells[i] = cell_of(one);
            }
            marked(&mut grid, row, &ctx.styles);
            if let Some((from, to)) = row.selected {
                let one = Selected { row: 0, from, to };
                ctx.quad(selected(&one, row.at, cell), held);
            }
            let cursor = row.cursor.filter(|(col, _)| *col < row.cells.len());
            if let Some((col, true)) = cursor {
                solid(&mut grid, (col, 0), ground);
            }
            ctx.grid(grid);
            if let Some((col, false)) = cursor {
                let x = row.at.0 + col as f32 * cell.width;
                let caret = ctx.styles.caret();
                ctx.border(Rect::new(x, row.at.1, cell.width, cell.height), caret);
            }
        }
    });
}

/// The band under one row's selected columns.
fn selected(one: &Selected, origin: (f32, f32), cell: CellSize) -> Rect {
    Rect::new(
        origin.0 + one.from as f32 * cell.width,
        origin.1 + one.row as f32 * cell.height,
        one.to.saturating_sub(one.from) as f32 * cell.width,
        cell.height,
    )
}

/// The cells, the cursor drawn as the cell with its colours swapped.
pub fn grid_of(
    screen: &Screen,
    origin: (f32, f32),
    sized: (f32, CellSize),
    ground: Color,
) -> CellGrid {
    let mut grid = cells_of(screen, origin, sized);
    if let Some(at) = cursor_of(screen) {
        solid(&mut grid, at, ground);
    }
    grid
}

fn cells_of(screen: &Screen, (x, y): (f32, f32), (size, cell): (f32, CellSize)) -> CellGrid {
    let mut grid = CellGrid::new(x, y, screen.cols, screen.rows, size, cell);
    for (i, cell) in screen.cells.iter().enumerate() {
        grid.cells[i] = cell_of(cell);
    }
    grid
}

fn cell_of(cell: &ScreenCell) -> Cell {
    Cell {
        ch: if cell.spacer { WIDE_SPACER } else { cell.ch },
        fg: color(cell.fg),
        bg: cell.bg.map(color).unwrap_or(Color::TRANSPARENT),
        bold: cell.bold,
    }
}

fn cursor_of(screen: &Screen) -> Option<(usize, usize)> {
    screen
        .cursor
        .filter(|(col, row)| *col < screen.cols && *row < screen.rows)
}

/// The cell under the cursor with its colours swapped.
fn solid(grid: &mut CellGrid, (col, row): (usize, usize), ground: Color) {
    let under = *grid.cell(col, row);
    let bg = match under.bg.is_transparent() {
        true => ground,
        false => under.bg,
    };
    grid.set(
        col,
        row,
        Cell {
            fg: bg,
            bg: under.fg,
            ..under
        },
    );
}

/// The cell under the cursor on `accent`, its glyph in `ground`.
fn lit(grid: &mut CellGrid, (col, row): (usize, usize), (accent, ground): (Color, Color)) {
    let under = *grid.cell(col, row);
    grid.set(
        col,
        row,
        Cell {
            fg: ground,
            bg: accent,
            ..under
        },
    );
}

fn color(rgb: Rgb) -> Color {
    Color::rgb(rgb.r, rgb.g, rgb.b)
}

/// The hits a search found on the row's cells, on their ground.
fn marked(grid: &mut CellGrid, row: &CellRow, styles: &crate::base::style::Styles) {
    let wide = grid.cells.len();
    for ((from, to), standing) in &row.found {
        let bg = match standing {
            true => styles.standing(),
            false => styles.found(),
        };
        (*from..(*to).min(wide)).for_each(|at| grid.cells[at].bg = bg);
    }
}

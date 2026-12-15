//! A terminal's screen against its pane's foot: the rows in use end at the foot, the prompt's
//! rows stand in a band there under Groove's own row, or hide under the agent's line.

use groove_controllers::AppState;
use groove_controllers::shell_service::{Shell, Shells, Terminal};
use groove_gfx::{Edges, Rect};
use groove_types::Screen;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::top_rule;
use groove_ui_kit::widgets::screen;

use crate::ctx::Ctx;
use crate::layout::Used;

/// The band at the command line's foot that holds bash's prompt or the agent's line.
pub(crate) fn foot_band(ctx: &mut Ctx, band: Rect) {
    top_rule(ctx, band, ctx.styles.panel_edge());
}

/// The screen of `shell` in `pane`; `agent` when the agent's line stands for its prompt.
pub(super) fn anchored(
    ctx: &mut Ctx,
    (pane, shell, app): (Rect, &Shell, &AppState),
    terminal: &Terminal,
    (focused, agent): (bool, bool),
) {
    let id = shell.id;
    let (sm, height) = (ctx.tokens.sm, ctx.cell.height);
    let inner = pane.pad(Edges::all(sm));
    let (shown, used, banded) = measured(terminal, agent);
    let anchored = terminal.anchored();
    let lift = (inner.h - used as f32 * height) * f32::from(u8::from(anchored));
    let origin = (inner.x, inner.y + lift);
    let Some(from) = banded else {
        ctx.app.hits.grid_at(id, origin, None);
        let shown_in = whole(pane, (origin.1, height), sm);
        return screen(ctx, shown_in, origin, (&shown, focused));
    };
    let gap = told(sm, height);
    ctx.app.hits.grid_at(id, origin, Some((from, gap)));
    let top = origin.1 + from as f32 * height - sm - height;
    let [above, band] = column_in(pane, [Spec::tall(top - pane.y), Spec::fill()]);
    if above.h > 0.0 {
        foot_band(ctx, band);
    }
    let [row, _] = column_in(band.pad(Edges::all(sm)), [Spec::tall(height), Spec::fill()]);
    super::told::told_row(ctx, row, shell, app);
    let (output, line) = split(&shown, from);
    let lifted = origin.1 - gap;
    let shown_in = whole(above, (lifted, height), sm);
    screen(ctx, shown_in, (origin.0, lifted), (&output, focused));
    let at = (origin.0, origin.1 + from as f32 * height);
    screen(ctx, band, at, (&line, focused));
}

/// The rows each shown terminal uses; `None` while one is not anchored at its foot.
pub(crate) fn rows_used(shells: &Shells, agent: bool) -> Option<Vec<Used>> {
    let mut out = Vec::new();
    for shell in shells.shown() {
        let Some(terminal) = &shell.terminal else {
            continue;
        };
        if !terminal.anchored() {
            return None;
        }
        let here = agent && shells.focused() == Some(shell.id);
        let (_, used, banded) = measured(terminal, here);
        out.push(Used {
            output: banded.unwrap_or(used),
            prompt: banded.map(|from| used - from),
        });
    }
    Some(out)
}

/// How tall a pane stands to show `used`: its output padded, then the prompt's band.
pub(crate) fn rows_tall(used: Used, (cell, sm): (f32, f32)) -> f32 {
    let output = match used.output {
        0 => 0.0,
        rows => rows as f32 * cell + sm * 2.0,
    };
    let band = used
        .prompt
        .map_or(0.0, |rows| told(sm, cell) + rows as f32 * cell);
    output + band
}

/// Groove's row over a prompt, padded.
fn told(sm: f32, cell: f32) -> f32 {
    sm * 2.0 + cell
}

/// The screen as drawn, the rows it uses, and its prompt's first row while it stands in the band.
fn measured(terminal: &Terminal, agent: bool) -> (Screen, usize, Option<usize>) {
    let mut shown = terminal.screen();
    let prompt = terminal.prompt_from();
    if agent && let Some(from) = prompt {
        cut(&mut shown, from);
    }
    let used = match terminal.anchored() {
        true => used(&shown),
        false => shown.rows,
    };
    let banded = prompt.filter(|from| !agent && *from < used);
    (shown, used, banded)
}

/// `rect` from the first row drawn from `top` that stands whole under its top padding.
fn whole(rect: Rect, (top, height): (f32, f32), pad: f32) -> Rect {
    let first = ((rect.y + pad - top) / height).ceil().max(0.0);
    let hidden = (top + first * height - rect.y).clamp(0.0, rect.h);
    let [_, kept] = column_in(rect, [Spec::tall(hidden), Spec::fill()]);
    kept
}

/// How many rows from the top hold text or the cursor.
fn used(shown: &Screen) -> usize {
    let text = (0..shown.rows).rev().find(|at| !shown.line(*at).is_empty());
    let cursor = shown.cursor.map(|(_, row)| row);
    text.max(cursor).map_or(0, |last| last + 1)
}

/// The screen down to its first `rows` rows.
fn cut(shown: &mut Screen, rows: usize) {
    let rows = rows.min(shown.rows);
    shown.cells.truncate(rows * shown.cols);
    shown.rows = rows;
    shown.cursor = shown.cursor.filter(|(_, row)| *row < rows);
    shown.selected.retain(|one| one.row < rows);
}

/// The rows above `from`, and the rows from it on counted from it.
fn split(shown: &Screen, from: usize) -> (Screen, Screen) {
    let mut above = shown.clone();
    cut(&mut above, from);
    let mut below = shown.clone();
    below.cells.drain(..from * shown.cols);
    below.rows = shown.rows - from;
    below.cursor = shown
        .cursor
        .and_then(|(col, row)| row.checked_sub(from).map(|row| (col, row)));
    below.selected = shown
        .selected
        .iter()
        .filter(|one| one.row >= from)
        .map(|one| groove_types::Selected {
            row: one.row - from,
            ..*one
        })
        .collect();
    (above, below)
}

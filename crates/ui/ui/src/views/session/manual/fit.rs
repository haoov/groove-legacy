//! How tall the drawer stands for its terminal's rows, and the rule over the agent's line.

use groove_controllers::shell_service::Shell;
use groove_gfx::Rect;
use groove_ui_kit::shape::top_rule;

use crate::ctx::Ctx;
use crate::layout::Used;

/// The band at the command line's foot that holds the agent's line.
pub(crate) fn foot_band(ctx: &mut Ctx, band: Rect) {
    top_rule(ctx, band, ctx.styles.panel_edge());
}

/// The screen's rows the terminal uses; `None` while scrolled back or on the alternate screen.
pub(crate) fn rows_used(shell: &Shell, agent: bool, scrolled: bool) -> Option<Used> {
    let Some(terminal) = &shell.terminal else {
        return Some(Used::default());
    };
    let shape = terminal.shape();
    if shape.alternate || scrolled {
        return None;
    }
    let prompt = shape.prompt.and_then(|one| one.checked_sub(shape.above));
    let used = match (prompt, agent) {
        (Some(from), true) => from.min(shape.used),
        _ => shape.used,
    };
    let banded = prompt.filter(|from| !agent && *from < used);
    Some(Used {
        output: banded.unwrap_or(used),
        prompt: banded.map(|from| used - from),
    })
}

/// How tall a pane stands to show `used`: its rows, Groove's row over a prompt, its padding.
pub(crate) fn rows_tall(used: Used, (cell, sm): (f32, f32)) -> f32 {
    let rows = used.output + used.prompt.map_or(0, |rows| rows + 1);
    match rows {
        0 => 0.0,
        rows => rows as f32 * cell + sm * 2.0,
    }
}

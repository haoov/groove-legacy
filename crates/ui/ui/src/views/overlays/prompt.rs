//! The agent's prompt, glass over everything near the window's foot, centred as wide as the
//! palette: the commands `/` offers, what is typed, and the model with its context.

mod commands;

use groove_controllers::AppState;
use groove_gfx::{Align, Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::read::Typed;
use crate::hit::{Scroller, Target};
use crate::views::session::Prompt;
use crate::views::session::agent_pane::offered;
use crate::views::session::diff::wrap::{marked, pieces};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::{band, top_rule};
use groove_ui_kit::text::{Label, row};
use groove_ui_kit::widgets::{Depth, Pane, focus_ring, typed_line};

/// The most rows the prompt grows to; past them it scrolls.
const PROMPT_LINES: usize = 8;

const HINT: &str = "Reply to the agent, / for commands, $ for a shell command";

const SHELL_HINT: &str = "A command for Groove's bash; Backspace returns to the agent";

/// The open prompt, dropping into place as it appears by `open`.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: f32) {
    let (line, md) = (ctx.tokens.code_line, ctx.tokens.md);
    let wide = ctx.tokens.palette.min(ctx.window.w - ctx.tokens.xl);
    let shell = ui.agent.prompt.shell;
    let gutter = if shell { ctx.advance * 2.0 } else { 0.0 };
    let cols = ((wide - md * 2.0 - gutter) / ctx.advance).floor().max(1.0) as usize;
    let rows = pieces(&ui.agent.prompt.text(), cols);
    let shown = rows.len().clamp(1, PROMPT_LINES);
    let (offers, own) = offered::grouped(app, ui);
    let listed = commands::height(ctx, (&offers, own), ui.agent.offered);
    let typed_h = shown as f32 * line + md * 2.0;
    let tall = listed + typed_h + ctx.tokens.bar;
    let above = ctx.tokens.row + ctx.tokens.lg + crate::views::session::working::tall(ctx);
    let top = ctx.window.h - tall - above + ctx.tokens.sm * (1.0 - open);
    let column = ctx
        .window
        .align((wide, ctx.window.h), Align::Center, Align::Start);
    let panel = band(column, top, tall);
    ctx.layer();
    Pane::new().depth(Depth::Floating).draw(ctx, panel);
    ctx.hit(panel, Target::Prompt);
    let focused = ui.focus == crate::Focus::Agent;
    if focused {
        focus_ring(ctx, panel);
    }
    let mut room = panel;
    let [list, rest] = column_in(room, [Spec::tall(listed), Spec::fill()]);
    room = rest;
    commands::draw(ctx, list, (&offers, own), ui.agent.offered);
    let [rest, keys] = column_in(room, [Spec::fill(), Spec::tall(ctx.tokens.bar)]);
    room = rest;
    match shell {
        true => lined(ctx, app, keys),
        false => keyed(ctx, app, keys),
    }
    let inside = led(ctx, ui, room.pad(Edges::all(md)), gutter);
    let prompt = &ui.agent.prompt;
    let scroll = scrolled(prompt, &rows, (shown, line));
    let typed = typed(ctx, prompt, (inside, scroll), (&rows, focused));
    ctx.app
        .hits
        .scrolls(Scroller::Prompt, (rows.len() - shown) as f32 * line);
    ctx.app.hits.typing(typed);
}

/// The model and the context, under a rule.
fn keyed(ctx: &mut Ctx, app: &AppState, keys: Rect) {
    top_rule(ctx, keys, ctx.styles.panel_edge());
    let room = keys.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let used = crate::views::session::agent_pane::model::summary(app);
    Label::new(&used, ctx.styles.log(Role::Ghost)).draw(ctx, room);
}

/// The `$` before a shell line and the hint over an empty prompt; the room left for the rows.
fn led(ctx: &mut Ctx, ui: &Ui, mut inside: Rect, gutter: f32) -> Rect {
    let (line, prompt) = (ctx.tokens.code_line, &ui.agent.prompt);
    if prompt.shell {
        let dollar = ctx.styles.code(Role::Accent);
        row(ctx, band(inside, 0.0, line), 0.0, "$", dollar);
        inside = inside.pad(Edges::across(gutter, 0.0));
    }
    if prompt.is_empty() {
        let hint = if prompt.shell { SHELL_HINT } else { HINT };
        let faint = ctx.styles.code(Role::Faint);
        row(ctx, band(inside, 0.0, line), 0.0, hint, faint);
    }
    inside
}

/// Where Groove's bash stands: the user, its folder, and its kube context and namespace.
fn lined(ctx: &mut Ctx, app: &AppState, keys: Rect) {
    top_rule(ctx, keys, ctx.styles.panel_edge());
    let mut room = keys.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let session = app.session.selected.as_ref();
    let bound = session.and_then(|one| app.shell.bound(one));
    let Some(line) = bound.and_then(|one| one.line.as_ref()) else {
        let starting = Label::new("groove's bash starts", ctx.styles.log(Role::Ghost));
        starting.draw(ctx, room);
        return;
    };
    let gap = ctx.tokens.sm;
    Label::new(&line.user, ctx.styles.log(Role::Muted)).left(ctx, &mut room, gap);
    Label::new(&line.dir, ctx.styles.log(Role::Text)).left(ctx, &mut room, gap);
    if let Some((context, namespace)) = &line.kube {
        let kube = format!("{context}/{namespace}");
        Label::new(&kube, ctx.styles.log(Role::Accent)).left(ctx, &mut room, gap);
    }
}

/// How far the rows scroll: as the wheel left them, or to keep the caret in sight.
fn scrolled(prompt: &Prompt, rows: &[(usize, usize, usize)], (shown, line): (usize, f32)) -> f32 {
    let extent = (rows.len() - shown) as f32 * line;
    let mut scroll = prompt.scroll;
    if prompt.follow {
        let caret = prompt.buffer.caret();
        let at = rows
            .iter()
            .rposition(|&(on, start, _)| on == caret.line && start <= caret.column)
            .unwrap_or_default() as f32;
        let fewest = (at + 1.0) * line - shown as f32 * line;
        scroll = scroll.min(at * line).max(fewest);
    }
    scroll.clamp(0.0, extent)
}

/// The rows in sight, each with what is held on it and the caret where the keys are.
fn typed(
    ctx: &mut Ctx,
    prompt: &Prompt,
    (inside, scroll): (Rect, f32),
    (rows, focused): (&[(usize, usize, usize)], bool),
) -> Typed {
    let (line, style) = (ctx.tokens.code_line, ctx.styles.code(Role::Text));
    let mut drawn = Vec::new();
    ctx.clipped(inside, |ctx| {
        for (at, &piece) in rows.iter().enumerate() {
            let top = at as f32 * line - scroll;
            if top + line <= 0.0 || top >= inside.h {
                continue;
            }
            let span = band(inside, top, line);
            let (body, caret, held) = marked(&prompt.buffer, piece);
            let caret = caret.filter(|_| focused);
            typed_line(ctx, span, (&body, style), (caret, held));
            drawn.push((span, piece));
        }
    });
    Typed {
        rows: drawn,
        scroll,
    }
}

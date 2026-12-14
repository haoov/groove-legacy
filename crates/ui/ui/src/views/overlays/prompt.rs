//! The band at the command line's foot: the agent's line `›`, Groove's `:` line or its `?` line.

mod commands;

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::finder;
use crate::hit::read::Typed;
use crate::hit::{Scroller, Target};
use crate::palette::line;
use crate::views::session::Prompt;
use crate::views::session::agent_pane::{Band, offered};
use crate::views::session::diff::wrap::{marked, pieces};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::band;
use groove_ui_kit::text::{Label, row};
use groove_ui_kit::widgets::{Offer, typed_line};

use self::commands::Listed;

/// The mark, the placeholder and the hint at the right of each line.
const AGENT: (&str, &str, &str) = (
    "›",
    "Reply to the agent, or / for commands",
    "esc · the shell",
);
const GROOVE: (&str, &str, &str) = (
    ":",
    "A Groove command: noun, verb, arguments",
    "tab completes · esc · the shell",
);
const FIND: (&str, &str, &str) = (
    "?",
    "A source: file, grep, commit, session, worktree, ns, kind",
    "tab completes · esc · the shell",
);

fn marks(ui: &Ui) -> (&'static str, &'static str, &'static str) {
    match ui.agent.band {
        Band::Agent => AGENT,
        Band::Command => GROOVE,
        Band::Find => FIND,
    }
}

/// How tall the band's line stands in a drawer `wide`: a `cell` row per wrapped row.
pub fn tall(tokens: &Tokens, (cell, advance, wide): (f32, f32, f32), ui: &Ui) -> f32 {
    let cols = columns(tokens, advance, (wide, marks(ui).2));
    let rows = pieces(&ui.agent.line().text(), cols).len();
    (rows.max(1) + 1) as f32 * cell + tokens.sm * 2.0
}

/// The columns the typed text wraps at in a drawer `wide`, the `hint` kept at its right.
fn columns(tokens: &Tokens, advance: f32, (wide, hint): (f32, &str)) -> usize {
    let hint = hint.chars().count();
    let room = wide - tokens.sm * 2.0 - advance * (2 + hint) as f32 - tokens.md;
    (room / advance).floor().max(1.0) as usize
}

/// The agent's line across the command line's foot, while it stands open.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, _open: f32) {
    let (drawer, tall) = (ctx.app.layout.manual, ctx.app.layout.band);
    if tall <= 0.0 || drawer.is_empty() {
        return;
    }
    let [_, rect] = column_in(drawer, [Spec::fill(), Spec::tall(tall)]);
    let (line, md) = (ctx.cell.height, ctx.tokens.md);
    ctx.layer();
    crate::views::session::foot_band(ctx, rect);
    ctx.hit(rect, Target::Prompt);
    let focused = ui.focus == crate::Focus::Agent;
    let inside = above(ctx, app, ui, rect.pad(Edges::all(ctx.tokens.sm)));
    let (sign, empty, hint) = marks(ui);
    let mark = Spec::wide(ctx.cell.width * 2.0);
    let [glyph, room] = row_in(inside, [mark, Spec::fill()]);
    let accent = ctx.styles.shell(Role::Accent, ctx.terminal);
    row(ctx, band(glyph, 0.0, line), 0.0, sign, accent);
    let back = Spec::wide(ctx.cell.width * hint.chars().count() as f32);
    let [room, _, right] = row_in(room, [Spec::fill(), Spec::wide(md), back]);
    let back = Label::new(hint, ctx.styles.shell(Role::Ghost, ctx.terminal));
    back.draw(ctx, band(right, 0.0, line));
    let prompt = ui.agent.line();
    let cols = columns(&ctx.tokens, ctx.cell.width, (rect.w, hint));
    let rows = pieces(&prompt.text(), cols);
    let shown = ((room.h / line).floor() as usize).max(1);
    if prompt.is_empty() {
        let faint = ctx.styles.shell(Role::Faint, ctx.terminal);
        row(ctx, band(room, 0.0, line), 0.0, empty, faint);
    }
    let scroll = scrolled(prompt, &rows, (shown.min(rows.len()), line));
    let typed = typed(ctx, prompt, (room, scroll), (&rows, focused));
    let extent = rows.len().saturating_sub(shown) as f32 * line;
    ctx.app.hits.scrolls(Scroller::Prompt, extent);
    ctx.app.hits.typing(typed);
}

/// Groove's row and the `/` offers at the top of `inside`; what is left under them.
fn above(ctx: &mut Ctx, app: &AppState, ui: &Ui, inside: Rect) -> Rect {
    let line = ctx.cell.height;
    let gap = ctx.tokens.xs;
    let listed = listed(app, ui, (line, gap));
    let [told, list, rest] =
        column_in(inside, [Spec::tall(line), Spec::tall(listed), Spec::fill()]);
    let [list, _] = column_in(list, [Spec::fill(), Spec::tall(gap)]);
    if let Some(shell) = last_used(app) {
        crate::views::session::told_row(ctx, told, shell, app);
    }
    listing(app, ui, |listed| {
        commands::draw(ctx, (list, line), &listed, ui.agent.offered)
    });
    rest
}

/// What the band lists, handed to `with`: the `:` or `?` line's rows, or the `/` offers.
fn listing<R>(app: &AppState, ui: &Ui, with: impl FnOnce(Listed) -> R) -> R {
    let rows: Vec<(String, String)> = match ui.agent.band {
        Band::Command => line::rows(app, &ui.agent.command.text())
            .into_iter()
            .map(|one| (one.name, one.detail))
            .collect(),
        Band::Find => finder::line::rows(app, &ui.recent, &ui.agent.find.text())
            .into_iter()
            .map(|one| (one.name, one.detail))
            .collect(),
        Band::Agent => return offers(app, ui, with),
    };
    let offers = rows.iter().map(|(label, detail)| Offer { label, detail });
    with(Listed {
        offers: offers.collect(),
        own: 0,
        sign: "",
    })
}

fn offers<R>(app: &AppState, ui: &Ui, with: impl FnOnce(Listed) -> R) -> R {
    let (offers, own) = offered::grouped(app, ui);
    with(Listed {
        offers,
        own,
        sign: "/",
    })
}

/// The session's terminal that last had the keys.
fn last_used(app: &AppState) -> Option<&groove_controllers::shell_service::Shell> {
    let shells = app.shell.shells(app.session.selected.as_ref()?)?;
    shells.get(shells.focused()?)
}

/// How tall the `/` offers stand in the band, gap included.
pub fn listed(app: &AppState, ui: &Ui, (row, gap): (f32, f32)) -> f32 {
    match listing(app, ui, |listed| commands::rows(&listed, ui.agent.offered)) {
        0 => 0.0,
        rows => rows as f32 * row + gap,
    }
}

/// How far the rows scroll: as the wheel left them, or to keep the caret in sight.
fn scrolled(prompt: &Prompt, rows: &[(usize, usize, usize)], (shown, line): (usize, f32)) -> f32 {
    let extent = rows.len().saturating_sub(shown) as f32 * line;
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
    let (line, style) = (ctx.cell.height, ctx.styles.shell(Role::Text, ctx.terminal));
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

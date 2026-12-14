//! The command line at the middle's foot, on glass: its bar alone while folded, then the
//! terminals' grids, the agent's line at its foot while it stands open.

mod grid;
mod told;

pub(crate) use grid::foot_band;
pub(crate) use told::told_row;

use groove_controllers::AppState;
use groove_controllers::shell_service::{Shell, Shells};
use groove_gfx::{Edges, Rect};
use groove_types::SessionId;

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, Depth, Pane, Side, Tab, fold_turn, tab_group};

/// What the pointer does to a terminal's grid between events.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GridsUi {
    /// Wheel pixels not yet worth a line.
    pub carried: f32,
    /// Shift was held: the selection is ours even where the program reads the mouse.
    pub bypassed: bool,
}

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, session: &SessionId) {
    let rect = ctx.app.layout.manual;
    if rect.is_empty() {
        return;
    }
    let shells = app.shell.shells(session);
    if !ui.session.manual {
        return across(ctx, rect, ui, shells);
    }
    let paned = Pane::new()
        .depth(Depth::Floating)
        .headed(true)
        .draw(ctx, rect);
    let (line, body) = (paned.head.unwrap_or_default(), paned.room);
    bar(ctx, line, ui, shells);
    let Some(shells) = shells.filter(|one| !one.tabs.is_empty()) else {
        return said(
            ctx,
            body,
            "no terminal yet: + opens one in the session's directory",
        );
    };
    let shown = shells.shown();
    let panes = ctx.app.layout.shell_panes(&ctx.tokens, shown.len());
    let typing = ui.focus == crate::Focus::Terminal;
    for (shell, pane) in shown.iter().zip(panes) {
        let up = shells.focused() == Some(shell.id);
        let seen = (typing && up, ui.prompting() && up);
        grid(ctx, (pane, app), shell, (seen, shown.len() > 1));
    }
}

/// The fold, the section's name, a tab each, then what opens a tab and splits the one up.
fn bar(ctx: &mut Ctx, line: Rect, ui: &Ui, shells: Option<&Shells>) {
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let mut room = line.pad(Edges::across(sm, sm));
    actions(ctx, &mut room);
    folder(ui.session.manual).left(ctx, &mut room, md);
    let named = Label::new("command line", ctx.styles.label(Role::Muted));
    named.left(ctx, &mut room, md);
    let held = tabs(shells);
    let shown: Vec<_> = held
        .iter()
        .map(|(name, id, on)| tab(name, *id, *on))
        .collect();
    tab_group(ctx, &mut room, shown, (Side::Left, ctx.tokens.xs));
}

/// Folded to its head across the middle's width, as a rail window or the sidebar folds: a click
/// on it opens the drawer, its tabs and actions at the right.
fn across(ctx: &mut Ctx, line: Rect, ui: &Ui, shells: Option<&Shells>) {
    Pane::new()
        .depth(Depth::Floating)
        .headed(false)
        .draw(ctx, line);
    let row = groove_ui_kit::widgets::flat_row(ctx, line, Target::ShellFold, false);
    let mut room = row.pad(Edges::across(ctx.tokens.md, ctx.tokens.sm));
    actions(ctx, &mut room);
    let held = tabs(shells);
    let shown: Vec<_> = held
        .iter()
        .map(|(name, id, on)| tab(name, *id, *on))
        .collect();
    tab_group(ctx, &mut room, shown, (Side::Right, ctx.tokens.md));
    let heading = groove_ui_kit::widgets::Heading::new("command line").count(held.len());
    heading.fold(ui.session.manual).within(ctx, row, room);
}

/// The caret that folds the drawer or opens it.
fn folder(open: bool) -> Button<'static, Target> {
    Button::icon(Mark::Down, fold_turn(open), Target::ShellFold, Role::Faint)
}

/// What splits the selected tab and what opens a new one, at the right of `room`.
fn actions(ctx: &mut Ctx, room: &mut Rect) {
    let (ground, hover) = (ctx.styles.ground(), ctx.styles.glass_hover());
    let splits = Button::new("split", Target::ShellSplit, Role::Muted, ground);
    splits.flat().hover(hover).right(ctx, room, ctx.tokens.xs);
    let new = Button::icon(Mark::Add, 0, Target::ShellNew, Role::Muted);
    new.right(ctx, room, ctx.tokens.sm);
}

/// Each tab's name, the numbers of its terminals, its id, and whether it is up.
fn tabs(shells: Option<&Shells>) -> Vec<(String, u64, bool)> {
    let Some(shells) = shells else {
        return Vec::new();
    };
    shells
        .tabs
        .iter()
        .map(|one| {
            let numbers: Vec<String> = one
                .panes
                .iter()
                .map(|pane| shells.number(pane.id).to_string())
                .collect();
            let term = || format!("term {}", numbers.join(" · "));
            let name = one.name.clone().unwrap_or_else(term);
            (name, one.id, shells.selected == Some(one.id))
        })
        .collect()
}

/// One tab, a rounded row on the glass, and the cross that ends its terminals.
fn tab(name: &str, id: u64, selected: bool) -> Tab<'_, Target> {
    Tab::new(name, Target::ShellTab(id), selected)
        .keep_case()
        .close(Mark::Close, Target::ShellCloseTab(id))
}

/// One terminal's grid, or what stands in its place; a pane of several can close alone. `seen`:
/// whether it has the keys, whether the agent's line stands for its prompt.
fn grid(
    ctx: &mut Ctx,
    (pane, app): (Rect, &AppState),
    shell: &Shell,
    (seen, closable): ((bool, bool), bool),
) {
    ctx.hit(pane, Target::Shell(shell.id));
    match (&shell.terminal, &shell.failed) {
        (Some(terminal), _) => grid::anchored(ctx, (pane, shell, app), terminal, seen),
        (None, Some(why)) => said(ctx, pane, why),
        (None, None) => said(ctx, pane, "starting the shell…"),
    }
    if let Some(code) = shell.exited {
        let [_, line] = column_in(pane, [Spec::fill(), Spec::tall(ctx.tokens.row)]);
        let room = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        let words = format!("exited {code}");
        Label::new(&words, ctx.styles.small(Role::Faint)).draw(ctx, room);
    }
    if closable {
        let [top, _] = column_in(pane, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        let mut room = top.pad(Edges::across(0.0, ctx.tokens.xs));
        ctx.layer();
        let close = Button::icon(Mark::Close, 0, Target::ShellClose(shell.id), Role::Faint);
        close.right(ctx, &mut room, 0.0);
    }
}

fn said(ctx: &mut Ctx, pane: Rect, text: &str) {
    let room = pane.pad(Edges::all(ctx.tokens.md));
    let [line, _] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    Label::new(text, ctx.styles.body(Role::Faint)).draw(ctx, line);
}

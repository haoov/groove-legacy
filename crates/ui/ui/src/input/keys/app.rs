//! The app's own ring: what an action does from any pane.

use groove_controllers::{AppState, Command, session, shell, workspace};

use super::super::Key;
use super::panes::{in_rail, rail};
use crate::finder::Source;
use crate::keymap::Action;
use crate::views::session::View;
use crate::views::session::agent_pane::Band;
use crate::{Focus, Ui};

pub(super) fn run(action: Action, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let selected = app.session.selected.clone();
    match action {
        Action::Palette => return super::prompt::toggled(ui, app, Some(Band::Command)),
        Action::FindLine => return super::prompt::toggled(ui, app, Some(Band::Find)),
        Action::FindFile => return super::found::opened(ui, app, Source::Files),
        Action::SelectNamespace => return super::found::opened(ui, app, Source::Cluster),
        Action::SelectKind => return super::found::opened(ui, app, Source::Kinds),
        Action::SelectWorktree => return super::found::opened(ui, app, Source::Worktrees),
        Action::SelectSession => return super::found::opened(ui, app, Source::Sessions),
        Action::Settings if ui.settings.open => return ui.close_settings(),
        Action::Settings => return ui.open_settings(),
        Action::Board => return crate::input::pointer::board_toggled(ui),
        Action::NewExplorer => return new_explorer(),
        Action::CloseSession => return close_session(selected),
        Action::NextSession => return in_rail(Key::Down, ui, app, 1),
        Action::PreviousSession => return in_rail(Key::Up, ui, app, 1),
        Action::FocusLeft | Action::FocusRight => {
            ui.focus = beside(ui, action == Action::FocusRight);
        }
        Action::SplitUnder
        | Action::SplitBeside
        | Action::HalfLeft
        | Action::HalfRight
        | Action::HalfUp
        | Action::HalfDown => halved(action, ui, app),
        Action::ClosePane => ui.session.close_pane(),
        _ if action.swap_way().is_some() => swapped(action, ui),
        Action::FocusRail => rail(ui),
        Action::FocusAgent => return super::prompt::toggled(ui, app, Some(Band::Agent)),
        Action::TerminalInput => return super::prompt::toggled(ui, app, None),
        Action::FocusWorkspace => ui.focus = Focus::Middle,
        Action::FocusSidebar => aside(ui),
        Action::NextTab | Action::PreviousTab => return tabbed(action == Action::NextTab, ui, app),
        Action::Overview
        | Action::AgentTab
        | Action::Diff
        | Action::Files
        | Action::MrTab
        | Action::Resources
        | Action::GraphsTab => super::tabbed::tabbed(action, ui, app),
        Action::Terminals => terminals(ui),
        Action::NewTerminal => return new_terminal(ui, selected),
        Action::Reload => return vec![Command::Workspace(workspace::Command::Load)],
        _ => {}
    }
    Vec::new()
}

fn close_session(selected: Option<groove_types::SessionId>) -> Vec<Command> {
    let close = selected.map(|session| session::Command::Close { session });
    close.map(Command::Session).into_iter().collect()
}

fn new_explorer() -> Vec<Command> {
    let open = session::Command::OpenExplorer { title: None };
    vec![Command::Session(open)]
}

/// The sidebar given the keys, opened if folded; folded when it has them.
fn aside(ui: &mut Ui) {
    let held = !ui.session.folded && ui.focus == Focus::Sidebar;
    ui.session.folded = held;
    ui.focus = match held {
        true => Focus::Middle,
        false => Focus::Sidebar,
    };
}

/// The pane beside the one with the keys: the rail, each pane of the middle, the sidebar.
fn beside(ui: &mut Ui, right: bool) -> Focus {
    let inside = ui.focus.in_middle();
    if inside && ui.session.step(true, right) {
        return Focus::Middle;
    }
    let shown = |one: &Focus| match one {
        Focus::Rail => !ui.rail.stowed,
        Focus::Sidebar => !ui.session.folded,
        _ => true,
    };
    let panes: Vec<Focus> = [Focus::Rail, Focus::Middle, Focus::Sidebar]
        .into_iter()
        .filter(shown)
        .collect();
    let under = matches!(ui.focus, Focus::Middle | Focus::Drawer);
    let from = if under { Focus::Middle } else { ui.focus };
    let Some(at) = panes.iter().position(|one| *one == from) else {
        return ui.focus;
    };
    let next = match right {
        true => at + 1,
        false => at.saturating_sub(1),
    };
    match panes.get(next).copied() {
        Some(Focus::Middle) if !inside => {
            ui.session.enter(true, right);
            Focus::Middle
        }
        Some(one) if one != from => one,
        _ => ui.focus,
    }
}

/// The keys to the terminals, or back to the middle when they have them.
fn terminals(ui: &mut Ui) {
    ui.focus = match ui.focus == Focus::Drawer {
        true => Focus::Middle,
        false => Focus::Drawer,
    };
}

fn new_terminal(ui: &mut Ui, selected: Option<groove_types::SessionId>) -> Vec<Command> {
    let Some(session) = selected else {
        return Vec::new();
    };
    ui.focus = Focus::Drawer;
    ui.set_input(None);
    let (cols, rows) = groove_controllers::session::FIRST_SIZE;
    vec![Command::Shell(shell::Command::Open {
        session,
        cols,
        rows,
    })]
}

/// The selected session's next or previous terminal tab, from the last back to the first.
pub(super) fn terminal_tab(app: &AppState, forward: bool) -> Vec<Command> {
    let Some(session) = app.session.selected.clone() else {
        return Vec::new();
    };
    let Some(shells) = app.shell.shells(&session) else {
        return Vec::new();
    };
    let len = shells.tabs.len();
    let at = shells
        .tabs
        .iter()
        .position(|tab| Some(tab.id) == shells.selected)
        .unwrap_or(0);
    let next = match forward {
        true => (at + 1) % len.max(1),
        false => (at + len.max(1) - 1) % len.max(1),
    };
    let Some(tab) = shells.tabs.get(next) else {
        return Vec::new();
    };
    vec![Command::Shell(shell::Command::SelectTab {
        session,
        tab: tab.id,
    })]
}

/// The pane with the keys swapped with the pane that way, while the middle has the keys.
fn swapped(action: Action, ui: &mut Ui) {
    if let Some((beside, forward)) = action.swap_way().filter(|_| ui.focus.in_middle()) {
        ui.session.swap(beside, forward);
    }
}

/// The pane with the keys split, or the keys to the pane that way, past the middle's edge too.
fn halved(action: Action, ui: &mut Ui, app: &AppState) {
    if matches!(action, Action::SplitUnder | Action::SplitBeside) {
        let offered = View::offered(app);
        return ui.session.split(action == Action::SplitBeside, &offered);
    }
    let beside = matches!(action, Action::HalfLeft | Action::HalfRight);
    let forward = matches!(action, Action::HalfRight | Action::HalfDown);
    let shell = ui.focus == Focus::Drawer;
    if !beside && shell {
        if !forward {
            ui.focus = Focus::Middle;
        }
        return;
    }
    let inside = ui.focus.in_middle();
    if inside && ui.session.step(beside, forward) {
        ui.focus = Focus::Middle;
        return;
    }
    ui.focus = match (beside, forward) {
        (true, _) => self::beside(ui, forward),
        (false, true) => Focus::Drawer,
        (false, false) => Focus::Middle,
    };
}

/// The next or the previous terminal while one has the keys, else the tab's next or previous view.
fn tabbed(forward: bool, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if ui.focus == Focus::Drawer {
        return terminal_tab(app, forward);
    }
    if let View::Kubernetes(pinned) = ui.session.view {
        return object_view(forward, ui, app, pinned.is_some());
    }
    let offered = View::offered(app);
    let mode = ui.session.view.mode();
    let views: Vec<View> = mode
        .views()
        .iter()
        .copied()
        .filter(|one| offered.contains(one))
        .collect();
    if !views.is_empty() {
        ui.session.pick(stepped(ui.session.view, forward, &views));
    }
    Vec::new()
}

/// The open object's next or previous view: the pane's own when pinned, else the tab's.
fn object_view(forward: bool, ui: &mut Ui, app: &AppState, pinned: bool) -> Vec<Command> {
    use crate::views::session::resources::object_views;
    let Some(shown) = ui.session.object_view() else {
        return Vec::new();
    };
    let Some(tab) = ui.session.resources.tab_mut() else {
        return Vec::new();
    };
    let next = stepped(shown, forward, object_views(app, tab));
    match pinned {
        true => ui.session.view = View::Kubernetes(Some(next)),
        false => (tab.view, tab.scroll) = (next, 0.0),
    }
    Vec::new()
}

fn stepped<T: Copy + PartialEq>(at: T, forward: bool, up: &[T]) -> T {
    let Some(here) = up.iter().position(|one| *one == at) else {
        return up.first().copied().unwrap_or(at);
    };
    let len = up.len();
    match forward {
        true => up[(here + 1) % len],
        false => up[(here + len - 1) % len],
    }
}

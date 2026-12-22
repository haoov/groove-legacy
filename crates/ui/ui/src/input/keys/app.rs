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
        Action::ClosePane => return super::asked::closed(ui, app),
        _ if action.swap_way().is_some() => swapped(action, ui),
        Action::FocusRail => rail(ui),
        Action::FocusAgent => return super::prompt::toggled(ui, app, Some(Band::Agent)),
        Action::TerminalInput => return super::prompt::toggled(ui, app, None),
        Action::FocusWorkspace => ui.focus = Focus::Middle,
        Action::FocusSidebar => aside(ui),
        Action::NextTab | Action::PreviousTab => return tabbed(action == Action::NextTab, ui, app),
        Action::Back => return back(ui, app),
        Action::Overview
        | Action::AgentTab
        | Action::Diff
        | Action::Files
        | Action::MrTab
        | Action::Resources => super::tabbed::tabbed(action, ui, app),
        Action::Terminals => return terminals(ui, app),
        Action::Reload => return vec![Command::Workspace(workspace::Command::Load)],
        _ => {}
    }
    Vec::new()
}

/// The MR again from a job's log, the working tree again from a commit.
fn back(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    match ui.session.view {
        View::Job => crate::input::pointer::job_closed(ui),
        View::Diff | View::Files if app.workspace.commit.is_some() => {
            vec![Command::Workspace(workspace::Command::LeaveCommit)]
        }
        _ => Vec::new(),
    }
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

/// The keys to the terminal, opened if none runs, or back to the middle when it has them.
fn terminals(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if ui.focus == Focus::Drawer {
        ui.focus = Focus::Middle;
        return Vec::new();
    }
    ui.focus = Focus::Drawer;
    let session = app.session.selected.clone();
    let Some(session) = session.filter(|one| !app.shell.live(one)) else {
        return Vec::new();
    };
    let (cols, rows) = session::FIRST_SIZE;
    vec![Command::Shell(shell::Command::Open {
        session,
        cols,
        rows,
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
        (false, true) => {
            ui.agent.line_mut().input.set_normal();
            Focus::Drawer
        }
        (false, false) => Focus::Middle,
    };
}

/// The tab's next or previous view, while the terminal does not have the keys.
fn tabbed(forward: bool, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if ui.focus == Focus::Drawer {
        return Vec::new();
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
        false => tab.show(next),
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

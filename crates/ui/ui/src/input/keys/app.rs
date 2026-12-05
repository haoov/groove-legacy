//! The app's own ring: what an action does from any pane.

use groove_controllers::{AppState, Command, session, shell, workspace};

use super::super::Key;
use super::panes::{in_rail, rail};
use crate::finder::Source;
use crate::input::finding;
use crate::keymap::Action;
use crate::palette::Palette;
use crate::views::session::{Mode, View};
use crate::{Focus, Overlay, Ui};

pub(super) fn run(action: Action, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let selected = app.session.selected.clone();
    match action {
        Action::Palette => return palette(ui),
        Action::FindFile => return finding::opened(ui, app, Source::Files),
        Action::SelectNamespace => return finding::opened(ui, app, Source::Cluster),
        Action::SelectKind => return finding::opened(ui, app, Source::Kinds),
        Action::SelectWorktree => return finding::opened(ui, app, Source::Worktrees),
        Action::SelectSession => return finding::opened(ui, app, Source::Sessions),
        Action::Settings if ui.settings.open => return ui.close_settings(),
        Action::Settings => return ui.open_settings(),
        Action::Board => return crate::input::pointer::board_toggled(ui),
        Action::NewExplorer => return new_explorer(),
        Action::CloseSession => {
            let close = selected.map(|session| session::Command::Close { session });
            return close.map(Command::Session).into_iter().collect();
        }
        Action::NextSession => return in_rail(Key::Down, ui, app),
        Action::PreviousSession => return in_rail(Key::Up, ui, app),
        Action::FocusLeft | Action::FocusRight => {
            ui.focus = beside(ui, action == Action::FocusRight);
        }
        Action::SplitUnder
        | Action::SplitBeside
        | Action::HalfLeft
        | Action::HalfRight
        | Action::HalfUp
        | Action::HalfDown => halved(action, ui, app),
        Action::FocusRail => rail(ui),
        Action::FocusAgent => super::prompt::toggled(ui, app),
        Action::FocusWorkspace => ui.focus = middle(ui),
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

/// The palette, or closed when it stands open.
fn palette(ui: &mut Ui) -> Vec<Command> {
    if ui.close(|one| matches!(one, Overlay::Palette(_))).is_some() {
        return Vec::new();
    }
    ui.overlay = Some(Overlay::Palette(Palette::default()));
    vec![Command::Session(session::Command::ListRepos)]
}

fn new_explorer() -> Vec<Command> {
    let open = session::Command::OpenExplorer { title: None };
    vec![Command::Session(open)]
}

/// What holds the keys in the middle: the code or the cluster's, else the agent.
pub(super) fn middle(ui: &Ui) -> Focus {
    use crate::views::session::files::moded::{coding, kubing};
    match coding(ui) || kubing(ui) {
        true => Focus::Workspace,
        false => Focus::Agent,
    }
}

/// The sidebar given the keys, opened if folded; folded when it has them.
fn aside(ui: &mut Ui) {
    let held = !ui.session.folded && ui.focus == Focus::Sidebar;
    ui.session.folded = held;
    ui.focus = match held {
        true => middle(ui),
        false => Focus::Sidebar,
    };
}

/// The pane beside the one with the keys: the rail, the middle, the sidebar; this one at the edge.
fn beside(ui: &Ui, right: bool) -> Focus {
    let panes = [Focus::Rail, middle(ui), Focus::Sidebar];
    let from = match ui.focus {
        Focus::Terminal | Focus::Agent | Focus::Workspace => middle(ui),
        one => one,
    };
    let at = panes.iter().position(|one| *one == from).unwrap_or(1);
    let next = match right {
        true => at + 1,
        false => at.saturating_sub(1),
    };
    panes.get(next).copied().unwrap_or(from)
}

/// The palette on the selected worktree's files.
/// The terminals up and given the keys, or folded away when they have them.
fn terminals(ui: &mut Ui) {
    let held = ui.session.manual && ui.focus == Focus::Terminal;
    ui.session.manual = !held;
    ui.focus = match held {
        true => middle(ui),
        false => Focus::Terminal,
    };
}

fn new_terminal(ui: &mut Ui, selected: Option<groove_types::SessionId>) -> Vec<Command> {
    let Some(session) = selected else {
        return Vec::new();
    };
    ui.session.manual = true;
    ui.focus = Focus::Terminal;
    let (cols, rows) = groove_controllers::session::FIRST_SIZE;
    vec![Command::Shell(shell::Command::Open {
        session,
        cols,
        rows,
    })]
}

/// The mode beside `mode` among those `up`, from the last back to the first.
fn stepped(mode: Mode, forward: bool, up: &[Mode]) -> Mode {
    let at = up.iter().position(|one| *one == mode).unwrap_or(0);
    let len = up.len();
    match forward {
        true => up[(at + 1) % len],
        false => up[(at + len - 1) % len],
    }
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

/// The middle split or joined; or the keys to the half that way, and past the split's edge
/// across, to the pane that way.
fn halved(action: Action, ui: &mut Ui, app: &AppState) {
    if matches!(action, Action::SplitUnder | Action::SplitBeside) {
        let offered = View::offered(app);
        return ui.session.split(action == Action::SplitBeside, &offered);
    }
    let beside = matches!(action, Action::HalfLeft | Action::HalfRight);
    let forward = matches!(action, Action::HalfRight | Action::HalfDown);
    if ui.focus == Focus::Workspace && ui.session.step_half(beside, forward) {
        return;
    }
    match beside {
        true => ui.focus = self::beside(ui, forward),
        false => ui.focus = Focus::Workspace,
    }
}

/// The next or the previous terminal while one has the keys, else the next or previous mode.
fn tabbed(forward: bool, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    if ui.focus == Focus::Terminal {
        return terminal_tab(app, forward);
    }
    let offered = View::offered(app);
    let tabs: Vec<(Mode, View)> = Mode::ALL
        .into_iter()
        .filter_map(|mode| Some((mode, ui.session.brought(mode, &offered)?)))
        .collect();
    let here: Vec<Mode> = tabs.iter().map(|(mode, _)| *mode).collect();
    let next = stepped(ui.session.view.mode(), forward, &here);
    if let Some((_, view)) = tabs.into_iter().find(|(mode, _)| *mode == next) {
        ui.session.pick(view);
    }
    Vec::new()
}

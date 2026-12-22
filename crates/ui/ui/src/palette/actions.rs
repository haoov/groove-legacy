//! The every-day commands beyond the session's own: views, diff, MR, agent, task and look.

use groove_controllers::config_service::Preference;
use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command, agent, config, task, workspace};
use groove_types::{DiffMode, DiffView, ThemeName};

use super::{Entry, Run};
use crate::keymap::Action;

/// What a command asks of the window rather than of a service.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// What the keymap action does from its chord.
    Key(Action),
    Layout(DiffView),
    /// What the diff is read against: the base or the local changes.
    Against(DiffMode),
    /// A file of the selected worktree, opened in the Files mode.
    Open(String),
    /// The held row opened in a pane cut beside with `true`, else below.
    Split(bool),
}

fn act(path: &str, label: &str, act: Act) -> Entry {
    Entry::of(path, label, Run::Act(act))
}

/// Every command that applies now.
pub(super) fn actions(app: &AppState) -> Vec<Entry> {
    let Some(open) = app.session.selected() else {
        return themes(app);
    };
    let mut out = going(app, open);
    out.extend(diffing(app));
    if let Some(worktree) = app.session.selected_worktree() {
        out.extend(super::mr::entries(app, open, worktree));
    }
    out.extend(agent(open));
    out.extend(tasked(app, open));
    out.extend(themes(app));
    out
}

/// The views a noun opens, a new terminal, the worktree read again.
fn going(app: &AppState, open: &Open) -> Vec<Entry> {
    let mut out = vec![
        act("overview", "Overview", Act::Key(Action::Overview)),
        act("diff", "Diff", Act::Key(Action::Diff)),
        act("files", "Files", Act::Key(Action::Files)),
    ];
    if crate::views::session::mr::held(app).is_some() {
        out.push(act("mr", "MR", Act::Key(Action::MrTab)));
    }
    if open.holds_clusters() {
        out.push(act("kube", "Kubernetes", Act::Key(Action::Resources)));
    }
    out.extend([
        act(
            "worktree reload",
            "Reload the worktree",
            Act::Key(Action::Reload),
        ),
        act(
            "back",
            "Back to the MR or the working tree",
            Act::Key(Action::Back),
        ),
        act("open below", "Open the held row below", Act::Split(false)),
        act("open beside", "Open the held row beside", Act::Split(true)),
    ]);
    out
}

/// The diff's two views and its two modes, while a worktree is selected.
fn diffing(app: &AppState) -> Vec<Entry> {
    if app.session.selected_worktree().is_none() {
        return Vec::new();
    }
    let restart = Command::Workspace(workspace::Command::RestartServers);
    vec![
        act("diff inline", "Inline view", Act::Layout(DiffView::Inline)),
        act("diff split", "Split view", Act::Layout(DiffView::Split)),
        act(
            "diff base",
            "Against the base",
            Act::Against(DiffMode::Base),
        ),
        act(
            "diff local",
            "Local changes",
            Act::Against(DiffMode::Working),
        ),
        Entry::command("lsp restart", "Restart the language servers", restart),
    ]
}

fn agent(open: &Open) -> Vec<Entry> {
    let reload = agent::Command::Reload {
        session: open.session.id.clone(),
    };
    vec![Entry::command(
        "agent reload",
        "Reload the agent",
        Command::Agent(reload),
    )]
}

/// A task finished, or opened where it is filed.
fn tasked(app: &AppState, open: &Open) -> Vec<Entry> {
    if open.session.task.is_none() {
        return Vec::new();
    }
    let finish = task::Command::Finish {
        session: open.session.id.clone(),
    };
    let mut out = vec![Entry::command(
        "task finish",
        "Finish the task",
        Command::Task(finish),
    )];
    let worked = app.task.worked(&open.session);
    if let Some(url) = worked.and_then(|one| one.url.clone()) {
        let browse = Command::Task(task::Command::Browse { url });
        out.push(Entry::command(
            "task open",
            "Open the task where it is filed",
            browse,
        ));
    }
    out
}

/// Each theme but the one on, then the code's wrap turned the other way.
fn themes(app: &AppState) -> Vec<Entry> {
    let on = app.config.theme();
    let wrap = app.config.wrap_code();
    let label = match wrap {
        true => "Stop wrapping long lines",
        false => "Wrap long lines",
    };
    let flip = config::Command::SetPreference(Preference::WrapCode(!wrap));
    let wrapping = Entry::command("wrap", label, Command::Config(flip));
    let themed = ThemeName::ALL
        .into_iter()
        .filter(|one| *one != on)
        .map(|one| {
            let set = Command::Config(config::Command::SetPreference(Preference::Theme(one)));
            let path = format!("theme {}", one.label().replace(' ', "-"));
            Entry::command(path, format!("Theme: {}", one.label()), set)
        });
    themed.chain(std::iter::once(wrapping)).collect()
}

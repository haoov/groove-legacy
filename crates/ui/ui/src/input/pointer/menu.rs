//! The menus a click opens, and what picking a row of one does.

use groove_controllers::{AppState, Command, session, workspace};
use groove_types::WorktreeId;

use crate::hit::{Hits, Target};
use crate::input::Key;
use crate::{Corner, Focus, Losing, Menu, Of, Overlay, Ui};
use groove_ui_kit::base::ctx::Metrics;

/// The right button on a file's row opens its actions; anywhere else closes them.
pub(crate) fn asked(x: f32, y: f32, ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) {
    let target = hits.at(x, y);
    if let Some(
        target @ (Target::ResourceRow(_) | Target::ResourceOpen(_) | Target::ResourceDrift(..)),
    ) = target
    {
        ui.overlay = super::skilled::menu(ui, app, &target, (x, y)).map(Overlay::Menu);
        return;
    }
    let of = splitting(target.clone(), ui).or_else(|| match target {
        Some(Target::Listing | Target::Group(_)) if listing(ui) => {
            Some(Of::Listing(ui.session.flat))
        }
        Some(Target::Dir(path)) => Some(Of::Path { path, dir: true }),
        Some(Target::File(path)) if browsing(ui) => Some(Of::Path { path, dir: false }),
        Some(Target::OpenTab(path) | Target::CloseTab(path)) => Some(tab_of(app, path)),
        Some(Target::Code) => lines(ui, app, hits, metrics, (x, y)),
        Some(Target::Session(session)) => Some(session_of(app, session)),
        Some(Target::ResourceTab(at) | Target::ResourceClose(at)) => Some(Of::Object(at)),
        Some(Target::BoardRow(at)) => super::board::menu(ui, app, at),
        _ => None,
    });
    let menu = of.map(|of| Menu {
        at: (x, y),
        corner: Corner::TopLeft,
        of,
    });
    ui.overlay = menu.map(Overlay::Menu);
}

/// A session's row: its section, or none for a child, which follows its parent.
fn session_of(app: &AppState, session: groove_types::SessionId) -> Of {
    let open = app.session.get(&session);
    let top = open.filter(|one| !app.session.under_parent(one));
    let section = top.map(|one| one.state.section);
    Of::Session { session, section }
}

/// What a tab's menu acts on: the tab, and the others it may close without losing edits.
fn tab_of(app: &AppState, path: String) -> Of {
    let open = app
        .workspace
        .buffers()
        .map(|one| one.all())
        .unwrap_or_default();
    let owes = open.iter().any(|one| one.path == path && one.new.dirty());
    let others = open
        .iter()
        .filter(|one| one.path != path && !one.new.dirty())
        .map(|one| one.path.clone())
        .collect();
    Of::Tab { path, owes, others }
}

/// The lines a click asks about: the selection under it, else its line.
fn lines(ui: &Ui, app: &AppState, hits: &Hits, metrics: Metrics, at: (f32, f32)) -> Option<Of> {
    let (path, caret) = super::surface::at(ui, app, hits, metrics, at)?;
    let line = caret.line as u32;
    let held = selected(app, &path).filter(|(from, to)| (*from..=*to).contains(&line));
    let lines = held.unwrap_or((line, line));
    Some(Of::Line { path, lines })
}

/// The lines a selection of the open file covers.
fn selected(app: &AppState, path: &str) -> Option<(u32, u32)> {
    let open = app.workspace.active().filter(|one| one.path == path)?;
    let one = open.new.selections().iter().find(|one| !one.is_empty())?;
    let (from, to) = one.ends();
    Some((from.line as u32, to.line as u32))
}

/// Whether the modes Diff's sidebar lists the changed files.
fn listing(ui: &Ui) -> bool {
    crate::views::session::files::moded::diffing(ui)
}

/// Whether the sidebar is browsing the worktree rather than listing its change.
fn browsing(ui: &Ui) -> bool {
    crate::views::session::files::browsing(ui)
}

/// The answer that closes a tab, deletes a path or writes the cluster.
pub(super) fn lose(ui: &mut Ui) -> Vec<Command> {
    let asked = match ui.close(|one| matches!(one, Overlay::Losing(_))) {
        Some(Overlay::Losing(one)) => Some(one),
        _ => None,
    };
    let command = match asked {
        Some(Losing::Tab(path)) => workspace::Command::CloseFile { path },
        Some(Losing::Path(path)) => {
            workspace::Command::Path(groove_controllers::workspace_service::PathOp::Delete { path })
        }
        Some(Losing::Row(written)) => return asked_sync(ui, *written),
        None => return Vec::new(),
    };
    vec![Command::Workspace(command)]
}

/// A click while a menu is open: a row of it, or anywhere to close it.
pub(super) fn chosen(target: Option<Target>, ui: &mut Ui) -> Vec<Command> {
    let menu = match ui.close(|one| matches!(one, Overlay::Menu(_))) {
        Some(Overlay::Menu(one)) => Some(one),
        _ => None,
    };
    let (Some(Target::MenuRow(at)), Some(menu)) = (target, menu) else {
        return Vec::new();
    };
    if let Of::Listing(flat) = menu.of {
        ui.session.flat = !flat;
        return Vec::new();
    }
    if let Of::Object(open) = menu.of {
        let act = crate::views::overlays::actions::TAB.get(at);
        ui.session.resources.closed(open, act.copied());
        return Vec::new();
    }
    if let Some(commands) = split_chosen(&menu.of, at, ui) {
        return commands;
    }
    if let Of::Board(rows) = menu.of {
        return super::board::offered(ui, rows.get(at).cloned());
    }
    if menu.of == Of::LogRanges {
        super::resources::ranged(ui, at);
        return Vec::new();
    }
    let picked = crate::views::overlays::actions::picked(&menu.of, at);
    ui.overlay = picked.asking.map(Overlay::Losing);
    if picked.naming.is_some() {
        ui.session.naming = picked.naming;
        ui.focus = Focus::Sidebar;
    }
    if picked.drawer {
        ui.session.manual = true;
        ui.focus = Focus::Terminal;
    }
    if let Some(about) = picked.prompting {
        crate::input::ask::asked(ui, about);
    }
    picked.commands
}

pub(super) fn select_worktree(app: &AppState, worktree: WorktreeId) -> Vec<Command> {
    let Some(session) = app.session.selected.clone() else {
        return Vec::new();
    };
    vec![Command::Session(session::Command::SelectWorktree {
        session,
        worktree,
    })]
}

/// A click on a row is that row selected, then confirmed.
pub(super) fn palette_row(at: usize, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let Some(palette) = ui.palette_mut() else {
        return Vec::new();
    };
    palette.selected = at;
    let outcome = palette.key(Key::Enter, app);
    ui.closed_palette(outcome, app)
}

/// The write answered; a sync asked over an Application's diff opens its resources on the sync.
fn asked_sync(ui: &mut Ui, written: crate::views::session::resources::Written) -> Vec<Command> {
    let synced = matches!(
        written.write,
        crate::views::session::resources::Write::Sync { .. }
    );
    let tab = ui.session.resources.tab_mut();
    if let Some(tab) = tab.filter(|one| synced && one.link == written.link) {
        (tab.view, tab.scroll) = (crate::views::session::resources::ObjectView::Resources, 0.0);
    }
    vec![written.command()]
}

/// The file opened in Files, in the other half of the middle.
fn split_open(ui: &mut Ui, path: String) -> Vec<Command> {
    ui.session.beside(crate::views::session::View::Files);
    vec![Command::Workspace(workspace::Command::OpenFile {
        path,
        at: None,
    })]
}

/// The menus that open a view in split: a changed file's, a job's, an object's logs.
fn splitting(target: Option<Target>, ui: &Ui) -> Option<Of> {
    use crate::views::session::{mr::MrAct, resources::ObjectView};
    match target? {
        Target::File(path) if listing(ui) => Some(Of::Changed {
            path,
            flat: ui.session.flat,
        }),
        Target::ResourceView(ObjectView::Logs) => Some(Of::Logs),
        Target::MrAct(MrAct::OpenJob(id, name)) => Some(Of::Job { id, name }),
        _ => None,
    }
}

/// A row of a menu that opens a view in split, or of a file's menu: what it does.
fn split_chosen(of: &Of, at: usize, ui: &mut Ui) -> Option<Vec<Command>> {
    match (of, at) {
        (Of::Logs, _) => {
            ui.session
                .beside(crate::views::session::View::Kubernetes(Some(
                    crate::views::session::resources::ObjectView::Logs,
                )));
            Some(Vec::new())
        }
        (Of::Changed { path, .. }, 0) | (Of::Path { path, dir: false }, 0) => {
            Some(split_open(ui, path.clone()))
        }
        (Of::Changed { flat, .. }, _) => {
            ui.session.flat = !flat;
            Some(Vec::new())
        }
        (Of::Job { id, name }, _) => Some(super::mr::job_opened(
            ui,
            (id.clone(), name.clone()),
            at == 1,
        )),
        _ => None,
    }
}

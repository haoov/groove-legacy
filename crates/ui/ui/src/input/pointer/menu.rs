//! The menus a click opens, and what picking a row of one does.

use groove_controllers::{AppState, Command, session, workspace};
use groove_types::WorktreeId;

use crate::hit::{Hits, Target};
use crate::views::session::View;
use crate::{Acted, Corner, Focus, Menu, Of, Overlay, Ui};
use groove_ui_kit::base::ctx::Metrics;

/// The right button on a file's row opens its actions; anywhere else closes them.
pub(crate) fn asked(x: f32, y: f32, ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) {
    opened_at(
        (hits.at(x, y), Vec::new()),
        (x, y),
        ui,
        app,
        (hits, metrics),
    );
}

/// The menu of `target` opened at `(x, y)`, `acts` after what it offers; none when empty.
pub(crate) fn opened_at(
    (target, acts): (Option<Target>, Vec<Acted>),
    at: (f32, f32),
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) {
    ui.overlay = None;
    offered(target, at, ui, app, seen);
    match &mut ui.overlay {
        Some(Overlay::Menu(menu)) => menu.acts = acts,
        _ if !acts.is_empty() => {
            ui.overlay = Some(Overlay::Menu(Menu {
                at,
                corner: Corner::TopLeft,
                opened: Default::default(),
                of: Of::Acts,
                acts,
            }));
        }
        _ => {}
    }
}

/// What `target`'s own menu offers, opened at `(x, y)`.
fn offered(
    target: Option<Target>,
    (x, y): (f32, f32),
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) {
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
        opened: Default::default(),
        of,
        acts: Vec::new(),
    });
    ui.overlay = menu.map(Overlay::Menu);
}

/// A session's row and the section it stands in.
fn session_of(app: &AppState, session: groove_types::SessionId) -> Of {
    let section = app.session.get(&session).map(|one| one.state.section);
    Of::Session { session, section }
}

/// What a tab's menu acts on: the tab, and the others it may close without ask edits.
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

/// The action a pick of the open menu stands for, the menu closed; `None` for a row of its own.
pub(crate) fn act_picked(target: &Option<Target>, ui: &mut Ui) -> Option<Target> {
    let (Some(Target::MenuRow(at)), Some(menu)) = (target, ui.menu()) else {
        return None;
    };
    let own = crate::views::overlays::actions::rows(&menu.of).len();
    let act = menu.acts.get(at.checked_sub(own)?)?.target.clone();
    ui.overlay = None;
    Some(act)
}

/// Row `at` of the open menu picked.
pub(crate) fn menu_chosen(at: usize, ui: &mut Ui) -> Vec<Command> {
    chosen(Some(Target::MenuRow(at)), ui)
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
    ui.overlay = None;
    if let Some(ask) = picked.asking {
        ui.ask(ask);
    }
    if picked.naming.is_some() {
        *ui.session.naming = picked.naming;
        ui.focus = Focus::Sidebar;
    }
    if picked.drawer {
        ui.focus = Focus::Drawer;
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

/// The worktree selected, then shown on FORGE when it has an MR, else on DIFF.
pub(super) fn opened_worktree(ui: &mut Ui, app: &AppState, worktree: WorktreeId) -> Vec<Command> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let mr = app
        .delivery
        .row(&worktree, open.status_of(&worktree))
        .mr
        .is_some();
    let sent = select_worktree(app, worktree);
    let view = if mr { View::Forge } else { View::Diff };
    ui.session.pick(view);
    sent
}

/// The file opened in Files, in the other half of the middle.
fn split_open(ui: &mut Ui, path: String, beside: bool) -> Vec<Command> {
    ui.session
        .cut_with(crate::views::session::View::Files, beside);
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

/// `target` opened in the other pane, as its menu's first row does; none when it has no split.
pub(crate) fn split(target: Option<Target>, ui: &mut Ui, beside: bool) -> Option<Vec<Command>> {
    let of = match target {
        Some(Target::File(path)) if browsing(ui) => Of::Path { path, dir: false },
        target => splitting(target, ui)?,
    };
    match &of {
        Of::Changed { path, .. } => Some(split_open(ui, path.clone(), beside)),
        Of::Path { path, dir: false } => Some(split_open(ui, path.clone(), beside)),
        Of::Logs => Some(logs_cut(ui, beside)),
        Of::Job { id, name } => Some(super::mr::job_opened(
            ui,
            (id.clone(), name.clone()),
            Some(beside),
        )),
        _ => split_chosen(&of, 0, ui),
    }
}

/// The object's logs in a new pane cut under or beside the one with the keys.
fn logs_cut(ui: &mut Ui, beside: bool) -> Vec<Command> {
    use crate::views::session::{View, resources::ObjectView};
    ui.session
        .cut_with(View::Kubernetes(Some(ObjectView::Logs)), beside);
    Vec::new()
}

/// A row of a menu that opens a view in split, or of a file's menu: what it does.
fn split_chosen(of: &Of, at: usize, ui: &mut Ui) -> Option<Vec<Command>> {
    match (of, at) {
        (Of::Logs, _) => Some(logs_cut(ui, true)),
        (Of::Changed { path, .. }, 0) | (Of::Path { path, dir: false }, 0) => {
            Some(split_open(ui, path.clone(), true))
        }
        (Of::Changed { flat, .. }, _) => {
            ui.session.flat = !flat;
            Some(Vec::new())
        }
        (Of::Job { id, name }, _) => Some(super::mr::job_opened(
            ui,
            (id.clone(), name.clone()),
            (at == 1).then_some(true),
        )),
        _ => None,
    }
}

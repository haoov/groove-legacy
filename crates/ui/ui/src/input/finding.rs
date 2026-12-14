//! What a pick on the `?` line does.

use groove_controllers::{AppState, Command, session, workspace};

use crate::finder::{Picked, Source};
use crate::views::session::View;
use crate::{Focus, Ui};

/// A pick acted on, kept first among its source's recent ones.
pub(crate) fn picked(ui: &mut Ui, app: &AppState, picked: Picked) -> Vec<Command> {
    remembered(ui, &picked);
    picking(ui, app, picked)
}

fn picking(ui: &mut Ui, app: &AppState, picked: Picked) -> Vec<Command> {
    match picked {
        Picked::File(path) => file(ui, path),
        Picked::At(path, line) => {
            ui.session.bring(View::Files);
            ui.focus = Focus::Workspace;
            let caret = groove_types::Caret::new(line.saturating_sub(1) as usize, 0);
            let at = Some(groove_types::Selection::at(caret));
            vec![Command::Workspace(workspace::Command::OpenFile {
                path,
                at,
            })]
        }
        Picked::Commit(sha) => {
            ui.session.bring(View::Diff);
            vec![Command::Workspace(workspace::Command::OpenCommit { sha })]
        }
        Picked::Session(session) => {
            let open = app.session.open.iter().any(|one| one.session.id == session);
            let command = match open {
                true => session::Command::Select { session },
                false => session::Command::Open { session },
            };
            vec![Command::Session(command)]
        }
        Picked::Worktree(session, worktree) => worktree_of(app, (session, worktree)),
        Picked::Scope(line, how) => scoped(ui, app, (line, how)),
        Picked::Kind(value) => {
            let open = app.session.selected();
            let kind = open.and_then(|open| crate::palette::kind_chosen(app, open, &value));
            let held = &mut ui.session.resources;
            (held.kind, held.scroll, held.showing) = (kind.or(held.kind.take()), 0.0, None);
            ui.session.bring(View::KUBERNETES);
            ui.focus = Focus::Workspace;
            Vec::new()
        }
    }
}

/// The file opened in `FILES`.
fn file(ui: &mut Ui, path: String) -> Vec<Command> {
    ui.session.bring(View::Files);
    ui.focus = Focus::Workspace;
    vec![Command::Workspace(workspace::Command::OpenFile {
        path,
        at: None,
    })]
}

/// The worktree selected in its session, that session opened first when it is another; the mode stays.
fn worktree_of(
    app: &AppState,
    (session, worktree): (groove_types::SessionId, groove_types::WorktreeId),
) -> Vec<Command> {
    let mut out = Vec::new();
    if app.session.selected.as_ref() != Some(&session) {
        out.push(Command::Session(session::Command::Open {
            session: session.clone(),
        }));
    }
    out.push(Command::Session(session::Command::SelectWorktree {
        session,
        worktree,
    }));
    out
}

/// A context or a namespace chosen on KUBERNETES, as the scope panel chooses it.
fn scoped(
    ui: &mut Ui,
    app: &AppState,
    (line, how): (
        crate::views::session::resources::ScopeLine,
        crate::views::session::resources::How,
    ),
) -> Vec<Command> {
    use crate::views::session::resources::{ScopeLine, Scoping, choose};
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let mut scoping = Scoping::new(crate::hit::Picks::Namespaces);
    ui.session.bring(View::KUBERNETES);
    let listed = match &line {
        ScopeLine::Known(context) => Some(groove_controllers::cluster::Command::ListNamespaces {
            context: context.clone(),
        }),
        _ => None,
    };
    let mut out = choose(&line, how, (open, &mut ui.session.resources, &mut scoping));
    out.extend(listed.map(Command::Cluster));
    out
}

/// A pick kept first among its source's recent ones.
fn remembered(ui: &mut Ui, picked: &Picked) {
    use crate::finder::remember;
    use crate::views::session::resources::ScopeLine;
    let (source, keys): (Source, Vec<String>) = match picked {
        Picked::File(path) => (Source::Files, vec![path.clone()]),
        Picked::Session(id) => (Source::Sessions, vec![id.to_string()]),
        Picked::Worktree(_, worktree) => (Source::Worktrees, vec![worktree.to_string()]),
        Picked::Kind(value) => (Source::Kinds, vec![value.clone()]),
        Picked::Scope(line @ ScopeLine::Namespace(_), _) => (Source::Cluster, vec![line.label()]),
        _ => return,
    };
    for key in keys.iter().rev() {
        remember(&mut ui.recent, source, key);
    }
}

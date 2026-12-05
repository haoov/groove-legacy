//! The finder opened on a source, its keys and clicks, and what a pick does once it closes.

use groove_controllers::{AppState, Command, session, workspace};

use crate::finder::{Finder, Outcome, Picked, Source};
use crate::hit::Target;
use crate::views::session::View;
use crate::{Focus, Overlay, Ui};

/// The finder on `source`, or closed when it stands open on it.
pub(crate) fn opened(ui: &mut Ui, app: &AppState, source: Source) -> Vec<Command> {
    let same = |one: &Overlay| matches!(one, Overlay::Finder(open) if open.source == source);
    if ui.close(same).is_some() {
        return Vec::new();
    }
    let (mut finder, mut commands) = Finder::on(source, app);
    finder.recent = ui.recent.clone();
    commands.extend(finder.peek(app));
    ui.overlay = Some(Overlay::Finder(finder));
    commands
}

/// A click in the finder: a source switched to, a hit picked; outside it, the finder closed.
pub(crate) fn clicked(
    target: &Option<Target>,
    ui: &mut Ui,
    app: &AppState,
) -> Option<Vec<Command>> {
    let finder = ui.finder_mut()?;
    let outcome = match target {
        Some(Target::FinderSource(source)) => {
            finder.switch(*source);
            let mut commands = finder.asked(app);
            commands.extend(finder.peek(app));
            Outcome {
                commands,
                ..Outcome::default()
            }
        }
        Some(Target::FinderSide(side, at)) => {
            if *side != finder.side {
                finder.sided(app, *side);
            }
            finder.selected = *at;
            match side {
                true => finder.key((crate::input::Key::Enter, false), app),
                false => Outcome::default(),
            }
        }
        Some(Target::FinderHit(at)) => {
            finder.selected = *at;
            finder.key((crate::input::Key::Enter, false), app)
        }
        Some(Target::Finder) => Outcome::default(),
        _ => Outcome {
            close: true,
            ..Outcome::default()
        },
    };
    Some(closed(ui, app, outcome))
}

/// What a key or a click left: the box closed when asked, and the pick acted on.
pub(crate) fn closed(ui: &mut Ui, app: &AppState, outcome: Outcome) -> Vec<Command> {
    let mut out = outcome.commands;
    if let Some(picked) = &outcome.picked {
        remembered(ui, picked);
    }
    if outcome.close {
        ui.close(|one| matches!(one, Overlay::Finder(_)));
    }
    if let Some(picked) = outcome.picked {
        out.extend(picking(ui, app, picked));
    }
    out
}

fn picking(ui: &mut Ui, app: &AppState, picked: Picked) -> Vec<Command> {
    match picked {
        Picked::Files(paths) => files(ui, paths),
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

/// Each file opened in `FILES`, several kept as tabs rather than replacing one another.
fn files(ui: &mut Ui, paths: Vec<String>) -> Vec<Command> {
    ui.session.bring(View::Files);
    ui.focus = Focus::Workspace;
    let kept = paths.len() > 1;
    let opened = |path: String| {
        let open = workspace::Command::OpenFile {
            path: path.clone(),
            at: None,
        };
        let keep = kept.then_some(Command::Workspace(workspace::Command::KeepFile { path }));
        std::iter::once(Command::Workspace(open)).chain(keep)
    };
    paths.into_iter().flat_map(opened).collect()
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

/// A pick kept first among its source's recent ones, here and in the finder still open.
fn remembered(ui: &mut Ui, picked: &Picked) {
    use crate::finder::remember;
    use crate::views::session::resources::ScopeLine;
    let (source, keys): (Source, Vec<String>) = match picked {
        Picked::Files(paths) => (Source::Files, paths.clone()),
        Picked::Session(id) => (Source::Sessions, vec![id.to_string()]),
        Picked::Worktree(_, worktree) => (Source::Worktrees, vec![worktree.to_string()]),
        Picked::Kind(value) => (Source::Kinds, vec![value.clone()]),
        Picked::Scope(line @ ScopeLine::Namespace(_), _) => (Source::Cluster, vec![line.label()]),
        _ => return,
    };
    for key in keys.iter().rev() {
        remember(&mut ui.recent, source, key);
    }
    let recent = ui.recent.clone();
    if let Some(finder) = ui.finder_mut() {
        finder.recent = recent;
    }
}

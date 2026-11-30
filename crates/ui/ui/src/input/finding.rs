//! The finder opened on a source, its keys and clicks, and what a pick does once it closes.

use groove_controllers::{AppState, Command, session, workspace};

use crate::finder::{Finder, Outcome, Picked, Source};
use crate::hit::Target;
use crate::views::session::Mode;
use crate::{Focus, Overlay, Ui};

/// The finder on `source`, or closed when it stands open on it.
pub(crate) fn opened(ui: &mut Ui, app: &AppState, source: Source) -> Vec<Command> {
    let same = |one: &Overlay| matches!(one, Overlay::Finder(open) if open.source == source);
    if ui.close(same).is_some() {
        return Vec::new();
    }
    let (finder, mut commands) = Finder::on(source);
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
            Outcome {
                commands: finder.peek(app),
                ..Outcome::default()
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
        Picked::Files(paths) => {
            ui.session.bring(Mode::Files);
            ui.focus = Focus::Workspace;
            let kept = paths.len() > 1;
            paths
                .into_iter()
                .flat_map(|path| {
                    let open = workspace::Command::OpenFile {
                        path: path.clone(),
                        at: None,
                    };
                    let keep =
                        kept.then_some(Command::Workspace(workspace::Command::KeepFile { path }));
                    std::iter::once(Command::Workspace(open)).chain(keep)
                })
                .collect()
        }
        Picked::Session(session) => {
            let open = app.session.open.iter().any(|one| one.session.id == session);
            let command = match open {
                true => session::Command::Select { session },
                false => session::Command::Open { session },
            };
            vec![Command::Session(command)]
        }
        Picked::Worktree(session, worktree) => {
            let mut out = Vec::new();
            if app.session.selected.as_ref() != Some(&session) {
                let open = session::Command::Open {
                    session: session.clone(),
                };
                out.push(Command::Session(open));
            }
            ui.session.bring(Mode::Diff);
            out.push(Command::Session(session::Command::SelectWorktree {
                session,
                worktree,
            }));
            out
        }
    }
}

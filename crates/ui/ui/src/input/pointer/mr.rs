//! What the MR tab's buttons do: a thread shown on `DIFF`, a reply started, the forge asked,
//! a fix sent to the agent aimed at this MR or its pipeline.

use groove_controllers::delivery::{self, DraftAct, ThreadAct};
use groove_controllers::{AppState, Command, agent, workspace};
use groove_types::{Anchor, MrThread};

use crate::Ui;
use crate::views::session::mr::{MrAct, read};
use crate::views::session::{Drafted, Noting};

pub(super) fn acted(ui: &mut Ui, app: &AppState, act: MrAct) -> Vec<Command> {
    let thread = |act: ThreadAct| vec![Command::Delivery(delivery::Command::Thread(act))];
    match act {
        MrAct::Show(id) => match anchored(app, &id) {
            Some((anchor, resolved)) => on_base(ui, (&id, resolved), anchor),
            None => Vec::new(),
        },
        MrAct::Reply(id) => {
            ui.session.noting = Some(Noting::under(id));
            ui.focus = crate::Focus::Workspace;
            Vec::new()
        }
        MrAct::Resolve(id, resolve) => thread(ThreadAct::Resolve {
            thread: id,
            resolve,
        }),
        MrAct::Edit(id, note) => {
            let body = said(app, &id, &note).unwrap_or_default();
            ui.session.noting = Some(Noting::edit(id, note, &body));
            ui.focus = crate::Focus::Workspace;
            Vec::new()
        }
        MrAct::Delete(note) => thread(ThreadAct::Delete { note }),
        other => further(ui, app, other),
    }
}

/// What the review draft's and the pipeline's buttons do.
fn further(ui: &mut Ui, app: &AppState, act: MrAct) -> Vec<Command> {
    match act {
        MrAct::Show(_) | MrAct::Reply(_) | MrAct::Resolve(..) | MrAct::Edit(..) => Vec::new(),
        MrAct::Delete(_) => Vec::new(),
        MrAct::Verdict(verdict) => drafted(DraftAct::Verdict(verdict)),
        MrAct::DropFinding(at) => drafted(DraftAct::Drop(at)),
        MrAct::Post => drafted(DraftAct::Post),
        MrAct::Redraft(part) => redraft(ui, app, part),
        MrAct::ShowAt(path, line) => on_base(ui, ("", false), Anchor::line(path, line)),
        MrAct::Review => fixed(app, "groove:co-review", |read| read.details.web_url.clone()),
        MrAct::Create => created(app),
        MrAct::OpenJob(id, name) => job_opened(ui, (id, name), false),
        MrAct::CloseJob => closed(ui),
        MrAct::JobSection(section) => {
            *ui.session
                .scroll_of_mut(crate::views::session::Surface::Job) = f32::MAX;
            vec![Command::Delivery(delivery::Command::JobSection { section })]
        }
        MrAct::FixNotes => fixed(app, "groove:fix-notes", |read| read.details.web_url.clone()),
        MrAct::FixCi => fixed(app, "groove:fix-ci", |read| {
            read.ci
                .as_ref()
                .map(|ci| ci.url.clone())
                .unwrap_or_default()
        }),
    }
}

/// `DIFF` against the base, where a line of the MR stands whether or not the work is local.
fn on_base(ui: &mut Ui, thread: (&str, bool), anchor: Anchor) -> Vec<Command> {
    let base = workspace::Command::SetMode {
        mode: groove_types::DiffMode::Base,
    };
    let shown = super::sidebar::revealed(ui, thread, anchor);
    std::iter::once(Command::Workspace(base))
        .chain(shown)
        .collect()
}

fn drafted(act: DraftAct) -> Vec<Command> {
    vec![Command::Delivery(delivery::Command::Draft(act))]
}

/// A box over a part of the selected worktree's review draft, its words in it.
fn redraft(ui: &mut Ui, app: &AppState, part: Drafted) -> Vec<Command> {
    let Some(draft) = crate::views::session::mr::draft_of(app) else {
        return Vec::new();
    };
    let said = match part {
        Drafted::Says => Some(draft.says.clone()),
        Drafted::Finding(at) => draft.findings.get(at).map(|one| one.body.clone()),
    };
    if let Some(said) = said {
        ui.session.noting = Some(Noting::drafting(part, &said));
        ui.focus = crate::Focus::Workspace;
    }
    Vec::new()
}

/// What the note says now.
fn said(app: &AppState, thread: &str, note: &str) -> Option<String> {
    let thread = read(app)?.threads.iter().find(|one| one.id == thread)?;
    Some(thread.notes.iter().find(|one| one.id == note)?.body.clone())
}

/// Where the thread's first note stands in the diff, and whether it is resolved.
fn anchored(app: &AppState, id: &str) -> Option<(Anchor, bool)> {
    let thread: &MrThread = read(app)?.threads.iter().find(|one| one.id == id)?;
    let first = thread.notes.first()?;
    let at = first.position.as_ref()?;
    let path = at.new_path.clone().or_else(|| at.old_path.clone())?;
    let line = at.new_line.or(at.old_line).unwrap_or(1);
    Some((Anchor::line(path, line), first.resolved))
}

/// The skill sent to the session's agent, aimed at what `aimed` names.
fn fixed(
    app: &AppState,
    skill: &str,
    aimed: impl Fn(&groove_controllers::delivery_service::Snapshot) -> String,
) -> Vec<Command> {
    let (Some(open), Some(read)) = (app.session.selected(), read(app)) else {
        return Vec::new();
    };
    let send = agent::Command::SendSkill {
        session: open.session.id.clone(),
        id: skill.to_string(),
        args: Some(aimed(read)).filter(|one| !one.is_empty()),
    };
    vec![Command::Agent(send)]
}

/// What the agent is told when the forge has no MR yet.
const CREATE: &str = "Create the MR for this worktree's branch.";

/// The agent asked to open the branch's MR.
fn created(app: &AppState) -> Vec<Command> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let session = open.session.id.clone();
    let text = CREATE.to_string();
    vec![Command::Agent(agent::Command::Say { session, text })]
}

/// A job's log opened in place of the forge, or in the other half; it takes the keys.
pub(super) fn job_opened(ui: &mut Ui, (id, name): (String, String), split: bool) -> Vec<Command> {
    use crate::views::session::{Surface, View};
    match split {
        true => ui.session.beside(View::Job),
        false => ui.session.pick(View::Job),
    }
    ui.focus = crate::Focus::Workspace;
    *ui.session.scroll_of_mut(Surface::Job) = f32::MAX;
    vec![Command::Delivery(delivery::Command::ReadJob { id, name })]
}

/// The job's log closed: its half goes back to the forge, or the split joins.
fn closed(ui: &mut Ui) -> Vec<Command> {
    use crate::views::session::View;
    ui.session.close_view(View::Job, View::Forge);
    vec![Command::Delivery(delivery::Command::CloseJob)]
}

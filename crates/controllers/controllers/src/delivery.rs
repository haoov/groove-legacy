//! The `delivery` controller: one function per user action on the `delivery` service.

mod draft;
mod job;
pub(crate) mod mr;
pub(crate) mod poll;
mod queue;
pub(crate) mod threads;

use groove_delivery_service::MrAct;
use groove_types::{Repo, SessionId, Worktree, WorktreeId};

use crate::{AppState, Services, Spawner};

pub use draft::DraftAct;
pub use poll::{known, poll, polls};
pub use threads::{Say, ThreadAct};

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// `delivery.refresh_mr`: the selected worktree's MR, read again now.
    RefreshMr,
    /// `delivery.browse_mr`: an MR's page, in the browser.
    BrowseMr { url: String },
    /// `delivery.review_queue`: the MRs the forges ask this user to review.
    ReviewQueue,
    /// `delivery.create_mr`: the worktree's branch offered to its base.
    CreateMr,
    /// `delivery.update_mr`: its title and body written again from the box.
    UpdateMr,
    /// `delivery.close_mr`: closed, with nothing merged.
    CloseMr,
    /// A thread opened on lines of the diff, or one of the MR's threads answered or resolved.
    Thread(ThreadAct),
    /// What the commit box says on the merge request: a comment, or a verdict.
    Say(Say),
    /// The user's hand on the review the agent drafted, or the review posted.
    Draft(DraftAct),
    /// `delivery.read_job`: one pipeline job's log, read for the MR tab.
    ReadJob { id: String, name: String },
    /// `delivery.job_caret`: the caret moved in the job's log.
    JobCaret { edit: groove_types::Edit },
    /// `delivery.job_copy`: what the caret holds in the job's log, copied.
    JobCopy,
    /// `delivery.close_job`: the MR again in place of the job's log.
    CloseJob,
    /// `delivery.job_section`: one section of the job's log shown, or all of it.
    JobSection { section: Option<usize> },
}

impl Command {
    pub fn id(&self) -> &'static str {
        match self {
            Command::RefreshMr => "delivery.refresh_mr",
            Command::BrowseMr { .. } => "delivery.browse_mr",
            Command::ReviewQueue => "delivery.review_queue",
            Command::CreateMr => "delivery.create_mr",
            Command::UpdateMr => "delivery.update_mr",
            Command::CloseMr => "delivery.close_mr",
            Command::Thread(act) => act.id(),
            Command::Say(say) => say.id(),
            Command::Draft(act) => act.id(),
            Command::ReadJob { .. } => "delivery.read_job",
            Command::JobCaret { .. } => "delivery.job_caret",
            Command::JobCopy => "delivery.job_copy",
            Command::CloseJob => "delivery.close_job",
            Command::JobSection { .. } => "delivery.job_section",
        }
    }

    /// Whether it writes on what the surface shows, which a commit never allows.
    fn writes(&self) -> bool {
        matches!(self, Command::Thread(_))
    }
}

pub fn dispatch(
    command: Command,
    state: &mut AppState,
    services: &Services,
    spawner: &dyn Spawner,
) {
    if state.workspace.readonly() && command.writes() {
        return;
    }
    match command {
        Command::RefreshMr => poll::refresh_selected(state, services, spawner),
        Command::BrowseMr { url } => crate::spawn::record(spawner, async move {
            groove_delivery_service::browse(&url).await
        }),
        Command::ReviewQueue => queue::read(state, services, spawner),
        Command::Draft(act) => draft::act(state, services, spawner, act),
        Command::ReadJob { id, name } => job::read(state, services, spawner, (id, name)),
        Command::JobCaret { edit } => job::caret(state, &edit),
        Command::JobCopy => job::copy(state, services, spawner),
        Command::CloseJob => state.delivery.job = None,
        Command::JobSection { section } => {
            if let Some(job) = state.delivery.job.as_mut() {
                job.show(section);
            }
        }
        Command::CreateMr => mr::here(state, services, spawner, MrAct::Open),
        Command::UpdateMr => mr::here(state, services, spawner, MrAct::Edit),
        Command::CloseMr => mr::here(state, services, spawner, MrAct::Close),
        Command::Thread(act) => threads::here(state, services, spawner, act),
        Command::Say(say) => threads::say_here(state, services, spawner, say),
    }
}

/// The threads the surface shows: the selected worktree's.
pub(crate) fn show(state: &mut AppState) {
    let worktree = state.session.selected_worktree().map(|one| one.id.clone());
    let open = state.session.selected();
    let draft = worktree
        .as_ref()
        .and_then(|one| open?.drafts.get(one))
        .cloned();
    state.delivery.show(worktree.as_ref(), draft.as_ref());
}

/// The session a write belongs to, and the worktree and repo it lands on.
#[derive(Debug, Clone)]
pub(crate) struct Whose {
    pub session: SessionId,
    pub repo: Repo,
    pub worktree: Worktree,
}

impl Whose {
    /// The worktree by id, in whichever session holds it.
    pub(crate) fn of(state: &AppState, worktree: &WorktreeId) -> Option<Self> {
        let (open, repo, worktree) = state.session.find(worktree)?;
        Some(Self {
            session: open.session.id.clone(),
            repo: repo.clone(),
            worktree: worktree.clone(),
        })
    }

    /// The selected session's selected worktree.
    pub(crate) fn selected(state: &AppState) -> Option<Self> {
        let id = state.session.selected_worktree()?.id.clone();
        Self::of(state, &id)
    }
}

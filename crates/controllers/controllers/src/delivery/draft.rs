//! The user's hand on the review the agent drafted: its verdict, its words, its findings, then
//! the one review posted.

use groove_types::{ReviewDraft, ReviewVerdict};

use super::Whose;
use crate::asker::Asker;
use crate::{AppState, Continuation, Services, Spawner};

/// One change the user makes to the selected worktree's draft.
#[derive(Debug, Clone, PartialEq)]
pub enum DraftAct {
    Verdict(ReviewVerdict),
    Says(String),
    /// A finding's words written again, by its place.
    Finding(usize, String),
    Drop(usize),
    /// The draft posted as one review, then gone.
    Post,
    Discard,
}

impl DraftAct {
    pub fn id(&self) -> &'static str {
        match self {
            DraftAct::Post => "delivery.post_review",
            DraftAct::Discard => "delivery.discard_review",
            _ => "delivery.edit_review",
        }
    }
}

pub(super) fn act(state: &mut AppState, services: &Services, spawner: &dyn Spawner, act: DraftAct) {
    let Some(whose) = Whose::selected(state) else {
        return;
    };
    let Some(open) = state.session.get_mut(&whose.session) else {
        return;
    };
    let Some(draft) = open.drafts.get_mut(&whose.worktree.id) else {
        return;
    };
    match act {
        DraftAct::Verdict(verdict) => draft.verdict = verdict,
        DraftAct::Says(says) => draft.says = says,
        DraftAct::Finding(at, body) => {
            if let Some(one) = draft.findings.get_mut(at) {
                one.body = body;
            }
        }
        DraftAct::Drop(at) if at < draft.findings.len() => drop(draft.findings.remove(at)),
        DraftAct::Drop(_) => {}
        DraftAct::Post => return post(state, services, spawner, whose),
        DraftAct::Discard => return discarded(state, services, spawner, &whose),
    }
    let draft = draft.clone();
    super::show(state);
    kept(services, spawner, &whose, draft);
}

/// The draft written down as it now stands.
fn kept(services: &Services, spawner: &dyn Spawner, whose: &Whose, draft: ReviewDraft) {
    let (service, session, worktree) = (
        services.session.clone(),
        whose.session.clone(),
        whose.worktree.id.clone(),
    );
    crate::spawn::record(spawner, async move {
        service.write_draft((&session, &worktree), &draft).await
    });
}

/// The draft posted as one review; once the forge took it, gone, and the MR read again.
fn post(state: &mut AppState, services: &Services, spawner: &dyn Spawner, whose: Whose) {
    let open = state.session.get(&whose.session);
    let Some(draft) = open
        .and_then(|one| one.drafts.get(&whose.worktree.id))
        .cloned()
    else {
        return;
    };
    let (service, job) = (services.delivery.clone(), state.begin("posting the review"));
    spawner.spawn(Box::pin(async move {
        let done = service
            .post_review(&whose.repo, &whose.worktree.id, &draft)
            .await;
        Box::new(
            move |state: &mut AppState, services: &Services, spawner: &dyn Spawner| {
                state.end(job);
                if done.is_ok() {
                    discarded(state, services, spawner, &whose);
                    super::threads::landed(state, services, spawner, &whose);
                }
                Asker::Ui.answer(state, done, || "posted the review".to_string());
            },
        ) as Continuation
    }));
}

/// The draft gone from the session and from the disk.
fn discarded(state: &mut AppState, services: &Services, spawner: &dyn Spawner, whose: &Whose) {
    if let Some(open) = state.session.get_mut(&whose.session) {
        open.drafts.remove(&whose.worktree.id);
    }
    super::show(state);
    let (service, worktree) = (services.session.clone(), whose.worktree.id.clone());
    crate::spawn::record(spawner, async move { service.drop_draft(&worktree).await });
}

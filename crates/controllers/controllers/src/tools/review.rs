//! The review the agent drafts on someone else's MR, kept for the user to edit and post.

use groove_agent_service::Call;
use groove_types::{Finding, ReviewDraft, ReviewVerdict, Timestamp};

use crate::{AppState, Continuation, Services, Spawner};

/// The draft on its worktree at once, then stored; the agent answered once it is.
pub(super) fn write(state: &mut AppState, services: &Services, spawner: &dyn Spawner, call: Call) {
    let session = super::session(&call);
    let Some(worktree) = super::worktree(state, &call).map(|one| one.id) else {
        return call.reply.failed(super::NO_SESSION);
    };
    let verdict = match call.text("verdict") {
        Some("approve") => ReviewVerdict::Approve,
        Some("request_changes") => ReviewVerdict::RequestChanges,
        _ => ReviewVerdict::Comment,
    };
    let draft = ReviewDraft {
        verdict,
        says: call.text("says").unwrap_or_default().trim().to_string(),
        findings: findings(&call.arguments["findings"]),
        written_at: Timestamp::now(),
    };
    let Some(open) = state.session.get_mut(&session) else {
        return call.reply.failed(super::NO_SESSION);
    };
    open.drafts.insert(worktree.clone(), draft.clone());
    crate::delivery::show(state);
    let service = services.session.clone();
    spawner.spawn(Box::pin(async move {
        let count = draft.findings.len();
        match service.write_draft((&session, &worktree), &draft).await {
            Ok(()) => call.reply.said(format!(
                "drafted the review with {count} findings; the user edits it and posts it"
            )),
            Err(e) => call.reply.failed(e.message.clone()),
        }
        Box::new(|_: &mut AppState, _: &Services, _: &dyn Spawner| {}) as Continuation
    }));
}

/// Each finding the agent named with a path, a line and words.
fn findings(listed: &serde_json::Value) -> Vec<Finding> {
    let each = listed.as_array().into_iter().flatten();
    each.filter_map(|one| {
        let body = one["body"].as_str()?.trim().to_string();
        let path = one["path"].as_str()?.to_string();
        let line = u32::try_from(one["line"].as_i64()?).ok()?;
        (!body.is_empty()).then_some(Finding { path, line, body })
    })
    .collect()
}

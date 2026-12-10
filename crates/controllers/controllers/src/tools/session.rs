//! What the session itself is: its repos, its worktrees, the pool, its skills.

use groove_agent_service::Call;
use groove_agent_service::tools::answers;
use groove_types::Repo;

use crate::{AppState, Services, Spawner};

/// The session the call comes from, with its repos and its worktrees.
pub(super) fn active(state: &AppState, call: Call) {
    let Some(open) = state.session.get(&super::session(&call)) else {
        return call.reply.failed(super::NO_SESSION);
    };
    call.reply.json(&answers::session(
        &open.session,
        &open.state,
        &open.repos,
        &open.worktrees,
    ));
}

/// Every clone in the pool, and whether this session already has it.
pub(super) fn repos(state: &AppState, services: &Services, spawner: &dyn Spawner, call: Call) {
    let held: Vec<String> = match state.session.get(&super::session(&call)) {
        Some(open) => open.repos.iter().map(Repo::slug).collect(),
        None => Vec::new(),
    };
    let service = services.session.clone();
    crate::spawn::answered(spawner, async move {
        match service.list_pool().await {
            Ok(pool) => {
                let each = pool
                    .iter()
                    .map(|entry| answers::pooled(entry, held.contains(&entry.slug)))
                    .collect();
                call.reply.json(&answers::counted("repos", each));
            }
            Err(e) => call.reply.failed(e.message),
        }
    });
}

/// One clone fast-forwarded from its origin, named by slug or project name.
pub(super) fn pull(services: &Services, spawner: &dyn Spawner, call: Call) {
    let Some(repo) = call.text("repo").map(str::to_string) else {
        return call.reply.failed("name the repo to pull");
    };
    let service = services.session.clone();
    crate::spawn::answered(spawner, async move {
        let pool = match service.list_pool().await {
            Ok(pool) => pool,
            Err(e) => return call.reply.failed(e.message),
        };
        let named = |one: &&groove_types::PoolEntry| {
            one.slug == repo || one.slug.rsplit('/').next() == Some(repo.as_str())
        };
        let Some(entry) = pool.iter().find(named) else {
            return call
                .reply
                .failed(format!("no clone in the pool is named {repo}"));
        };
        match groove_workspace_service::pull(&entry.path).await {
            Ok(()) => call.reply.json(&answers::pooled(entry, false)),
            Err(e) => call.reply.failed(e.message),
        }
    });
}

/// Every skill this session can be sent, with what each one is for.
pub(super) fn skills(state: &AppState, call: Call) {
    let Some(open) = state.session.get(&super::session(&call)) else {
        return call.reply.failed(super::NO_SESSION);
    };
    let offered = state.skill.skills_for(&open.session);
    let each = offered.iter().map(|one| answers::skill(one)).collect();
    call.reply.json(&answers::counted("skills", each));
}

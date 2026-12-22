//! Reviewing someone else's MR: the session it opens and the branch it checks out.

use groove_types::{Forge, ReviewMr, SessionId, Timestamp};

use crate::tests::fixture::{pooled_clone, sh, until};
use crate::{Command as Cmd, SyncSpawner, dispatch, session};

/// An MR on the fixture's own repo, its source branch already on origin.
fn asked() -> ReviewMr {
    ReviewMr {
        forge: Forge::Gitlab,
        project: "g/kiwi".into(),
        iid: 7,
        title: "fix: the parser".into(),
        author: "someone".into(),
        source_branch: "release/1.0".into(),
        target_branch: "main".into(),
        draft: false,
        web_url: "https://gitlab.example.com/g/kiwi/-/merge_requests/7".into(),
        updated_at: Timestamp::new(0),
        local_path: None,
        approved: false,
        review: None,
    }
}

fn opened(state: &mut crate::AppState, services: &crate::Services, spawner: &SyncSpawner) {
    dispatch(
        Cmd::Session(session::Command::OpenReview {
            project: "g/kiwi".into(),
            iid: 7,
        }),
        state,
        services,
        spawner,
    );
}

#[test]
fn a_review_opens_a_session_of_its_own_on_the_mrs_branch() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    dispatch(
        Cmd::Session(session::Command::ListRepos),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        !s.session.pool.is_empty()
    });
    *state.delivery.reviews = vec![asked()];

    opened(&mut state, &services, &spawner);
    let id = SessionId::new("review-g-kiwi-7");
    until(&spawner, &services, &mut state, |s| {
        s.session
            .get(&id)
            .is_some_and(|open| !open.worktrees.is_empty())
            || !s.errors.is_empty()
    });
    assert!(state.errors.is_empty(), "{:?}", state.errors);

    let open = state.session.get(&id).expect("the review's session");
    assert_eq!(open.session.task, None, "a review binds no task");
    assert_eq!(open.session.title, "fix: the parser");
    let worktree = open.worktrees.first().expect("its worktree");
    assert_eq!(worktree.branch, "release/1.0", "the mr's own branch");
    assert_eq!(worktree.base_ref.as_deref(), Some("main"));
    let head = sh(
        std::path::Path::new(&worktree.path),
        &["branch", "--show-current"],
    );
    assert_eq!(head.trim(), "release/1.0", "checked out where the mr is");
    assert!(
        state.agent.agent(&id).is_none(),
        "its agent waits for its first words"
    );
}

#[test]
fn opening_the_same_review_again_selects_the_session_it_already_has() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    dispatch(
        Cmd::Session(session::Command::ListRepos),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        !s.session.pool.is_empty()
    });
    *state.delivery.reviews = vec![asked()];
    opened(&mut state, &services, &spawner);
    let id = SessionId::new("review-g-kiwi-7");
    until(&spawner, &services, &mut state, |s| {
        s.session
            .get(&id)
            .is_some_and(|open| !open.worktrees.is_empty())
    });
    let held = state.session.open.len();

    state.session.selected = None;
    opened(&mut state, &services, &spawner);
    until(&spawner, &services, &mut state, |s| {
        s.session.selected.is_some()
    });
    assert_eq!(state.session.open.len(), held, "no second session for it");
    assert_eq!(state.session.selected.as_ref(), Some(&id));
}

#[test]
fn an_mr_the_queue_does_not_hold_opens_nothing() {
    let (_home, spawner, services, mut state) = crate::tests::fixture::fresh();
    opened(&mut state, &services, &spawner);
    assert!(state.session.open.is_empty());
    assert!(state.errors.is_empty(), "and nothing is reported");
}

#[test]
fn a_review_takes_the_clone_the_pool_holds_without_listing_it_first() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    *state.delivery.reviews = vec![asked()];
    assert!(state.session.pool.is_empty(), "nothing has listed it yet");

    opened(&mut state, &services, &spawner);
    let id = SessionId::new("review-g-kiwi-7");
    until(&spawner, &services, &mut state, |s| {
        s.session
            .get(&id)
            .is_some_and(|open| !open.worktrees.is_empty())
            || !s.errors.is_empty()
    });
    assert!(state.errors.is_empty(), "{:?}", state.errors);
    let open = state.session.get(&id).expect("the review's session");
    assert_eq!(open.repos.len(), 1, "the pool's own clone, not a new one");
}

#[test]
fn a_review_opens_on_the_whole_change_and_a_task_on_what_is_uncommitted() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    *state.delivery.reviews = vec![asked()];

    opened(&mut state, &services, &spawner);
    let id = SessionId::new("review-g-kiwi-7");
    until(&spawner, &services, &mut state, |s| {
        s.session
            .get(&id)
            .is_some_and(|open| !open.worktrees.is_empty())
    });
    assert_eq!(
        state.workspace.mode,
        groove_types::DiffMode::Base,
        "a review reads the branch's whole change"
    );

    let explorer = crate::tests::fixture::worktree(&mut state, &services, &spawner);
    assert!(!explorer.is_empty());
    until(&spawner, &services, &mut state, |s| s.pending.is_empty());
    assert_eq!(
        state.workspace.mode,
        groove_types::DiffMode::Working,
        "every other session reads what is not committed"
    );
}

#[test]
fn a_co_review_opens_the_review_beside_on_the_co_review_skill() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    dispatch(
        Cmd::Session(session::Command::ListRepos),
        &mut state,
        &services,
        &spawner,
    );
    until(&spawner, &services, &mut state, |s| {
        !s.session.pool.is_empty()
    });
    *state.delivery.reviews = vec![asked()];
    let co_review = session::Command::CoReview {
        project: "g/kiwi".into(),
        iid: 7,
    };
    dispatch(Cmd::Session(co_review), &mut state, &services, &spawner);
    let id = SessionId::new("review-g-kiwi-7");
    until(&spawner, &services, &mut state, |s| {
        s.agent.stream(&id).is_some()
            && crate::tests::fixture::heard(home.path(), id.as_str()).is_some_and(|(_, said)| {
                said.first().map(String::as_str) == Some(session::CO_REVIEW)
            })
    });
    assert_eq!(
        state.session.selected, None,
        "the user stays where they were"
    );
}

#[test]
fn an_mr_joins_the_selected_session_as_a_worktree_of_its_repo() {
    let (home, spawner, services, mut state) = crate::tests::fixture::fresh();
    pooled_clone(home.path());
    crate::tests::fixture::worktree(&mut state, &services, &spawner);
    let id = state.session.selected.clone().expect("the session");
    *state.delivery.reviews = vec![asked()];

    let join = session::Command::JoinReview {
        project: "g/kiwi".into(),
        iid: 7,
    };
    dispatch(Cmd::Session(join), &mut state, &services, &spawner);
    until(&spawner, &services, &mut state, |s| {
        s.session
            .get(&id)
            .is_some_and(|open| open.worktrees.len() == 2)
            || !s.errors.is_empty()
    });
    assert!(state.errors.is_empty(), "{:?}", state.errors);
    let open = state.session.get(&id).expect("the same session");
    assert_eq!(open.repos.len(), 1, "the repo it already held");
    let joined = open
        .worktrees
        .iter()
        .find(|one| one.branch == "release/1.0");
    let joined = joined.expect("the mr's branch beside the session's own");
    assert_eq!(joined.base_ref.as_deref(), Some("main"));
    assert!(
        state
            .session
            .get(&SessionId::new("review-g-kiwi-7"))
            .is_none(),
        "no review session of its own"
    );
}

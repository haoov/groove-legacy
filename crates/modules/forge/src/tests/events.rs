//! What happened on an MR beside its threads, on both forges: pushes, reviews, state changes.

use groove_types::{Happened, Pushed, ReviewState};
use serde_json::json;

fn system(body: &str, who: &str, at: &str) -> serde_json::Value {
    json!({ "notes": { "nodes": [{
        "body": body, "createdAt": at, "system": true, "resolvable": false, "resolved": false,
        "author": { "username": who }, "position": null
    }] } })
}

#[tokio::test]
async fn gitlab_s_system_notes_leave_the_threads_and_read_as_events_a_rebase_named() {
    let mut mr = super::gitlab::mr("opened");
    let discussions = mr["discussions"]["nodes"].as_array_mut().unwrap();
    discussions.extend([
        system(
            "added 2 commits\n\n<ul><li>1a2b3c4d5e6f - feat: one</li><li>9f8e7d6c - fix: two</li></ul>\n\n[Compare with previous version](x)",
            "alice",
            "2026-01-01T10:00:00Z",
        ),
        system("requested review from @bob and @carol", "alice", "2026-01-01T10:01:00Z"),
        system("approved this merge request", "bob", "2026-01-01T11:00:00Z"),
        system("marked this merge request as **ready**", "alice", "2026-01-01T12:00:00Z"),
        system(
            "added 12 commits\n\n<ul><li>a1b2c3d4...e5f6a7b8 - 12 commits from branch <code>main</code></li></ul>\n\n[Compare with previous version](x)",
            "alice",
            "2026-01-01T13:00:00Z",
        ),
        system(
            "changed title from <code>{-old-}</code> to <strong>{+new+}</strong> &amp; more",
            "alice",
            "2026-01-01T14:00:00Z",
        ),
    ]);
    let (_server, gitlab) = super::gitlab::gitlab(super::gitlab::by_branch(vec![mr])).await;
    let read = gitlab
        .find_mr(&super::gitlab::repo(), "b")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(read.threads.len(), 1, "only the reviewer's thread");
    let said: Vec<&Happened> = read.events.iter().map(|one| &one.what).collect();
    assert_eq!(
        said,
        [
            &Happened::Pushed(vec![
                Pushed {
                    sha: "1a2b3c4d".into(),
                    subject: "feat: one".into()
                },
                Pushed {
                    sha: "9f8e7d6c".into(),
                    subject: "fix: two".into()
                },
            ]),
            &Happened::ReviewAsked(vec!["bob".into(), "carol".into()]),
            &Happened::Reviewed(ReviewState::Approved),
            &Happened::Said("marked this merge request as **ready**".into()),
            &Happened::Rebased("main".into()),
            &Happened::Said("changed title from old to new & more".into()),
        ]
    );
    assert_eq!(read.events[2].who, "bob");
}

#[tokio::test]
async fn github_s_timeline_reads_as_events_its_pushes_joined_by_author() {
    let mut pr = super::github::pr();
    let commit = |sha: &str, subject: &str, at: &str| {
        json!({
            "__typename": "PullRequestCommit",
            "commit": { "abbreviatedOid": sha, "messageHeadline": subject, "committedDate": at,
                        "author": { "name": "Alice", "user": { "login": "alice" } } }
        })
    };
    pr["timelineItems"] = json!({ "nodes": [
        commit("1a2b3c4", "feat: one", "2026-01-01T10:00:00Z"),
        commit("9f8e7d6", "fix: two", "2026-01-01T10:05:00Z"),
        { "__typename": "ReviewRequestedEvent", "createdAt": "2026-01-01T10:06:00Z",
          "actor": { "login": "alice" }, "requestedReviewer": { "login": "bob" } },
        { "__typename": "PullRequestReview", "state": "COMMENTED",
          "submittedAt": "2026-01-01T10:30:00Z", "author": { "login": "bob" } },
        { "__typename": "PullRequestReview", "state": "CHANGES_REQUESTED",
          "submittedAt": "2026-01-01T11:00:00Z", "author": { "login": "bob" } },
        { "__typename": "MergedEvent", "createdAt": "2026-01-02T09:00:00Z", "actor": { "login": "alice" } }
    ] });
    let (_server, github) = super::github::github(super::github::by_branch(vec![pr])).await;
    let read = github
        .find_mr(&super::github::repo(), "b")
        .await
        .unwrap()
        .unwrap();
    let said: Vec<&Happened> = read.events.iter().map(|one| &one.what).collect();
    assert_eq!(
        said,
        [
            &Happened::Pushed(vec![
                Pushed {
                    sha: "1a2b3c4".into(),
                    subject: "feat: one".into()
                },
                Pushed {
                    sha: "9f8e7d6".into(),
                    subject: "fix: two".into()
                },
            ]),
            &Happened::ReviewAsked(vec!["bob".into()]),
            &Happened::Reviewed(ReviewState::ChangesRequested),
            &Happened::Said("merged".into()),
        ],
        "a review that only commented stands in the threads"
    );
}

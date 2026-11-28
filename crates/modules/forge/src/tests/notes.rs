//! A note of the user's own written again or taken away, on both forges, and which are theirs.

#[tokio::test]
async fn github_takes_a_review_comment_and_a_pull_request_comment_away_each_its_own_way() {
    let (server, github) =
        super::github::github(super::github::by_number(super::github::pr())).await;
    github
        .delete_note("PRRC_1")
        .await
        .expect("the review comment");
    github.delete_note("IC_1").await.expect("the comment");
    let sent = super::github::sent(&server).await;
    let review = super::github::variables(&sent, "deletePullRequestReviewComment(");
    assert_eq!(review["note"], "PRRC_1");
    let comment = super::github::variables(&sent, "deleteIssueComment(");
    assert_eq!(comment["note"], "IC_1");
}

#[tokio::test]
async fn gitlab_destroys_a_note_by_its_id() {
    let (server, gitlab) =
        super::gitlab::gitlab(super::gitlab::by_iid(super::gitlab::mr("opened"))).await;
    gitlab
        .delete_note("gid://gitlab/DiffNote/9")
        .await
        .expect("taken away");
    let sent = super::gitlab::sent(&server).await;
    let destroyed = sent
        .iter()
        .find(|one| {
            one["query"]
                .as_str()
                .is_some_and(|q| q.contains("destroyNote("))
        })
        .expect("the mutation");
    assert_eq!(destroyed["variables"]["note"], "gid://gitlab/DiffNote/9");
}

#[tokio::test]
async fn a_note_says_whether_the_viewer_wrote_it() {
    let (_server, gitlab) =
        super::gitlab::gitlab(super::gitlab::by_branch(vec![super::gitlab::mr("opened")])).await;
    let read = gitlab
        .find_mr(&super::gitlab::repo(), "b")
        .await
        .unwrap()
        .unwrap();
    let note = &read.threads[0].notes[0];
    assert_eq!(note.author, "reviewer");
    assert!(!note.mine, "the viewer is alice");
}

#[tokio::test]
async fn a_note_is_written_again_on_either_forge() {
    let (server, github) =
        super::github::github(super::github::by_number(super::github::pr())).await;
    github
        .edit_note("PRRC_1", "new words")
        .await
        .expect("the review comment");
    github
        .edit_note("IC_1", "new words")
        .await
        .expect("the comment");
    let sent = super::github::sent(&server).await;
    let review = super::github::variables(&sent, "updatePullRequestReviewComment(");
    assert_eq!(
        (review["note"].as_str(), review["body"].as_str()),
        (Some("PRRC_1"), Some("new words"))
    );
    assert_eq!(
        super::github::variables(&sent, "updateIssueComment(")["note"],
        "IC_1"
    );

    let (server, gitlab) =
        super::gitlab::gitlab(super::gitlab::by_iid(super::gitlab::mr("opened"))).await;
    gitlab
        .edit_note("gid://gitlab/Note/3", "new words")
        .await
        .expect("the note");
    let sent = super::gitlab::sent(&server).await;
    let updated = sent
        .iter()
        .find(|one| {
            one["query"]
                .as_str()
                .is_some_and(|q| q.contains("updateNote("))
        })
        .expect("the mutation");
    assert_eq!(updated["variables"]["body"], "new words");
}

//! A GitLab note placed on a line the MR did not change carries the old file's number too.

use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, ResponseTemplate};

use super::*;
use crate::gitlab::lines::old_of;

/// Line 3 kept, one line taken at old 4, two added at new 4 and 5; then line 20 kept far below.
const DIFF: &str = "@@ -1,5 +1,6 @@\n a\n b\n c\n-d\n+x\n+y\n e\n@@ -20,2 +21,2 @@\n t\n u\n";

#[test]
fn an_added_line_has_no_old_number_and_a_kept_one_has_its_own() {
    assert_eq!(old_of(DIFF, 2), Some(2), "kept before the change");
    assert_eq!(old_of(DIFF, 4), None, "added");
    assert_eq!(old_of(DIFF, 6), Some(5), "kept after it, one line down");
    assert_eq!(
        old_of(DIFF, 12),
        Some(11),
        "between hunks, shifted the same"
    );
    assert_eq!(old_of(DIFF, 21), Some(20), "in the second hunk");
}

#[tokio::test]
async fn a_note_on_a_kept_line_sends_its_old_number() {
    let (server, gitlab) = gitlab(by_iid(mr("opened"))).await;
    let diffs =
        serde_json::json!([{ "old_path": "src/lib.rs", "new_path": "src/lib.rs", "diff": DIFF }]);
    Mock::given(method("GET"))
        .and(path_regex("/diffs$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(diffs))
        .mount(&server)
        .await;
    let posted = crate::Posted {
        path: "src/lib.rs",
        from: 6,
        to: 6,
        body: "question: why?",
    };
    gitlab.note_on(&repo(), "7", posted).await.expect("posted");
    let sent = sent(&server).await;
    let note = sent.iter().find(|one| {
        one["query"]
            .as_str()
            .is_some_and(|q| q.contains("createLatestDiffNote"))
    });
    let at = &note.expect("the note")["variables"];
    assert_eq!(
        (at["from"].as_u64(), at["old"].as_u64()),
        (Some(6), Some(5))
    );
}

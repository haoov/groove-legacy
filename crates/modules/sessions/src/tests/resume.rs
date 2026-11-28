//! A session keeps the last resume its agent wrote.

use groove_types::{Resume, Timestamp};

use super::store::explorer;
use crate::{Store, Stored as _};

fn resume(summary: &str, at: i64) -> Resume {
    Resume {
        summary: summary.into(),
        done: vec!["the dock".into(), "the prompt".into()],
        needs_you: vec!["a thread on !44".into()],
        next: vec!["port the Kubernetes tab".into()],
        written_at: Timestamp::new(at),
        turns: Some(41),
    }
}

#[tokio::test]
async fn a_session_keeps_the_last_resume_written_and_lets_it_go_with_itself() {
    let store = Store::in_memory().await.unwrap();
    let session = explorer("explorer-1", 10);
    store.create_explorer(&session).await.unwrap();
    assert_eq!(store.resume_of(&session.id).await.unwrap(), None);

    let first = resume("The dock is done.", 20);
    store.write_resume(&session.id, &first).await.unwrap();
    assert_eq!(store.resume_of(&session.id).await.unwrap(), Some(first));

    let second = Resume {
        needs_you: Vec::new(),
        turns: None,
        ..resume("The dock and the prompt are pushed.", 30)
    };
    store.write_resume(&session.id, &second).await.unwrap();
    assert_eq!(store.resume_of(&session.id).await.unwrap(), Some(second));

    store.remove(&session.id).await.unwrap();
    assert_eq!(store.resume_of(&session.id).await.unwrap(), None);
}

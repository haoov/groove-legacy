//! A session keeps its plan, the summary and the steps, until the session goes.

use groove_types::{Author, Op, Plan, Summary, Timestamp};

use super::store::explorer;
use crate::{Store, Stored as _};

#[tokio::test]
async fn a_session_keeps_its_plan_with_resume_s_undo_and_lets_it_go_with_itself() {
    let store = Store::in_memory().await.unwrap();
    let session = explorer("explorer-1", 10);
    store.create_explorer(&session).await.unwrap();
    assert_eq!(store.plan_of(&session.id).await.unwrap(), Plan::default());

    let mut plan = Plan::default();
    let add = |text: &str| Op::Add {
        text: text.into(),
        before: None,
    };
    plan.apply(&[add("port"), add("push")], Author::You, Timestamp::new(20))
        .unwrap();
    plan.apply(&[Op::Tick(1)], Author::Resume, Timestamp::new(30))
        .unwrap();
    plan.summary = Some(Summary {
        text: "The port is done.".into(),
        written_at: Timestamp::new(30),
        turns: Some(41),
    });
    store.write_plan(&session.id, &plan).await.unwrap();
    assert_eq!(store.plan_of(&session.id).await.unwrap(), plan);

    store.remove(&session.id).await.unwrap();
    assert_eq!(store.plan_of(&session.id).await.unwrap(), Plan::default());
}

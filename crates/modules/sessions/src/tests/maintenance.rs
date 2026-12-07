use crate::Stored as _;

use super::store::{explorer, task, tasked};
use crate::Store;

#[tokio::test]
async fn a_task_keeps_its_maintenance_mark() {
    let store = Store::in_memory().await.unwrap();
    let task_session = tasked();
    store.create_task(&task_session, &task()).await.unwrap();
    store.set_maintenance(&task_session.id, true).await.unwrap();
    assert!(store.state(&task_session.id).await.unwrap().maintenance);
}

#[tokio::test]
async fn a_task_remembers_one_session_per_alert() {
    let store = Store::in_memory().await.unwrap();
    let from = tasked();
    store.create_task(&from, &task()).await.unwrap();
    let opened = explorer("explorer-alert", 2);
    store.create_explorer(&opened).await.unwrap();
    let alerted = groove_types::AlertSession {
        session: opened.id.clone(),
        from: from.id.clone(),
        dedup_key: "key-velero".into(),
        title: "VeleroBackupFailed".into(),
        priority: Some("Critical".into()),
        cluster: Some("prod-eu".into()),
        namespace: Some("velero".into()),
    };
    store.remember_alert(&alerted).await.unwrap();
    let kept = store.alert_sessions(&from.id).await.unwrap();
    assert_eq!(kept, std::slice::from_ref(&alerted));
    assert!(
        store.remember_alert(&alerted).await.is_err(),
        "one session per alert"
    );
    store.remove(&opened.id).await.unwrap();
    assert!(store.alert_sessions(&from.id).await.unwrap().is_empty());
}

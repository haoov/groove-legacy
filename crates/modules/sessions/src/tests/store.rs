use crate::Stored as _;
use groove_types::{RepoId, Session, SessionId, Timestamp};

use crate::{Error, Store};

pub(super) fn explorer(id: &str, at: i64) -> Session {
    Session {
        id: SessionId::new(id),
        title: format!("explorer {id}"),
        task: None,
        created_at: Timestamp::new(at),
    }
}

#[tokio::test]
async fn an_explorer_round_trips_and_renames() {
    let store = Store::in_memory().await.unwrap();
    let session = explorer("explorer-1", 10);
    store.create_explorer(&session).await.unwrap();
    assert_eq!(store.get(&session.id).await.unwrap(), Some(session.clone()));
    store.rename_explorer(&session.id, "renamed").await.unwrap();
    assert_eq!(
        store.get(&session.id).await.unwrap().unwrap().title,
        "renamed"
    );
    let missing = store
        .rename_explorer(&SessionId::new("nope"), "x")
        .await
        .unwrap_err();
    assert!(matches!(
        missing,
        Error::NotFound {
            what: "explorer",
            ..
        }
    ));
    assert!(store.get(&SessionId::new("nope")).await.unwrap().is_none());
}

#[tokio::test]
async fn only_an_explorer_goes_through_create_explorer() {
    let store = Store::in_memory().await.unwrap();
    let task = Session {
        task: Some(groove_types::ExternalId::new("page")),
        ..explorer("t-1", 0)
    };
    assert!(matches!(
        store.create_explorer(&task).await,
        Err(Error::WrongKind { .. })
    ));
}

#[tokio::test]
async fn the_state_leaf_defaults_upserts_and_lists_the_opened_in_order() {
    let store = Store::in_memory().await.unwrap();
    for (id, at) in [("a", 1), ("b", 2), ("c", 3)] {
        store.create_explorer(&explorer(id, at)).await.unwrap();
    }
    let a = SessionId::new("a");
    assert_eq!(store.state(&a).await.unwrap(), Default::default());

    store
        .set_opened(&SessionId::new("c"), Some(Timestamp::new(100)))
        .await
        .unwrap();
    store
        .set_opened(&a, Some(Timestamp::new(200)))
        .await
        .unwrap();
    store.set_seen(&a, Timestamp::new(201)).await.unwrap();
    store.set_auto_approve(&a, true).await.unwrap();
    let state = store.state(&a).await.unwrap();
    assert_eq!(state.opened_at, Some(Timestamp::new(200)));
    assert_eq!(state.seen_at, Some(Timestamp::new(201)));
    assert!(state.auto_approve);

    let opened: Vec<String> = store
        .opened()
        .await
        .unwrap()
        .into_iter()
        .map(|(s, _)| s.id.to_string())
        .collect();
    assert_eq!(opened, ["c", "a"], "in the order opened");

    store.set_opened(&SessionId::new("c"), None).await.unwrap();
    let opened: Vec<String> = store
        .opened()
        .await
        .unwrap()
        .into_iter()
        .map(|(s, _)| s.id.to_string())
        .collect();
    assert_eq!(opened, ["a"]);
}

#[tokio::test]
async fn remove_cascades_to_the_leaf_and_the_repos() {
    let store = Store::in_memory().await.unwrap();
    let a = SessionId::new("a");
    store.create_explorer(&explorer("a", 1)).await.unwrap();
    store.set_opened(&a, Some(Timestamp::new(1))).await.unwrap();
    sqlx::query("INSERT INTO repos (id, host, group_path, project, local_path) VALUES ('r', 'h', 'g', 'p', '/p')")
        .execute(store.db.pool())
        .await
        .unwrap();
    store
        .attach_repo(&a, &RepoId::new("r"), Timestamp::new(2))
        .await
        .unwrap();
    assert_eq!(store.repos_of(&a).await.unwrap(), [RepoId::new("r")]);

    store.remove(&a).await.unwrap();
    assert!(store.get(&a).await.unwrap().is_none());
    assert_eq!(store.state(&a).await.unwrap(), Default::default());
    assert!(store.repos_of(&a).await.unwrap().is_empty());
    assert!(store.opened().await.unwrap().is_empty());
}

pub(super) fn task() -> groove_types::Task {
    groove_types::Task {
        external_id: groove_types::ExternalId::new("github.com/haoov/groove#50"),
        short_id: "gh-haoov-groove-50".into(),
        title: "Harden Groove".into(),
        status: "In progress".into(),
        intent: None,
        priority: None,
        dates: groove_types::TaskDates::default(),
        estimate: None,
        logged: None,
        synced_at: Timestamp::new(0),
        provider: groove_types::ProviderId::Github,
        url: None,
        project: None,
        branch_tag: None,
    }
}

pub(super) fn tasked() -> Session {
    Session {
        id: SessionId::new("gh-haoov-groove-50"),
        title: "Harden Groove".into(),
        task: Some(groove_types::ExternalId::new("github.com/haoov/groove#50")),
        created_at: Timestamp::new(20),
    }
}

#[tokio::test]
async fn an_explorer_bound_to_a_task_keeps_its_id_and_what_it_held() {
    let store = Store::in_memory().await.unwrap();
    let explorer = explorer("explorer-1", 10);
    store.create_explorer(&explorer).await.unwrap();
    store.set_auto_approve(&explorer.id, true).await.unwrap();

    store.bind(&explorer.id, &task(), &[]).await.unwrap();
    let bound = store
        .get(&explorer.id)
        .await
        .unwrap()
        .expect("the same row");
    assert_eq!(bound.task, Some(task().external_id));
    assert_eq!(bound.title, "Harden Groove", "titled after its task");
    assert!(store.state(&explorer.id).await.unwrap().auto_approve);
}

#[tokio::test]
async fn only_a_session_with_no_task_is_bound() {
    let store = Store::in_memory().await.unwrap();
    let refused = store.bind(&SessionId::new("nope"), &task(), &[]).await;
    assert!(matches!(refused, Err(Error::WrongKind { .. })));

    let explorer = explorer("explorer-1", 10);
    store.create_explorer(&explorer).await.unwrap();
    store.bind(&explorer.id, &task(), &[]).await.unwrap();
    let again = store.bind(&explorer.id, &task(), &[]).await;
    assert!(matches!(again, Err(Error::WrongKind { .. })), "bound once");
}

#[tokio::test]
async fn a_session_holds_each_cluster_and_namespace_once_and_lets_them_go_with_it() {
    use groove_types::Attached;
    let store = Store::in_memory().await.unwrap();
    let session = explorer("explorer-1", 10);
    store.create_explorer(&session).await.unwrap();
    let whole = Attached {
        context: "hub".into(),
        namespace: None,
    };
    let shop = Attached {
        context: "staging".into(),
        namespace: Some("shop".into()),
    };
    for (one, at) in [(&whole, 1), (&shop, 2), (&whole, 3)] {
        store
            .attach_cluster(&session.id, one, Timestamp::new(at))
            .await
            .unwrap();
    }
    let held = store.clusters_of(&session.id).await.unwrap();
    assert_eq!(held, [whole.clone(), shop.clone()]);
    store.detach_cluster(&session.id, &whole).await.unwrap();
    assert_eq!(store.clusters_of(&session.id).await.unwrap(), [shop]);
    store.remove(&session.id).await.unwrap();
    assert!(store.clusters_of(&session.id).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_session_keeps_each_pinned_list_once_in_order_and_lets_it_go() {
    use groove_types::{Attached, KubeKind, Pin};
    let store = Store::in_memory().await.unwrap();
    let session = explorer("explorer-1", 10);
    store.create_explorer(&session).await.unwrap();
    let kind = |name: &str, plural: &str| KubeKind {
        group: String::new(),
        version: "v1".into(),
        kind: name.into(),
        plural: plural.into(),
        namespaced: true,
        watchable: true,
        short_names: vec!["po".into()],
    };
    let on = |context: &str, namespace: Option<&str>| Attached {
        context: context.into(),
        namespace: namespace.map(str::to_string),
    };
    let pods = Pin::new(
        &kind("Pod", "pods"),
        [on("staging", Some("shop")), on("hub", None)],
    );
    let services = Pin::new(&kind("Service", "services"), [on("hub", None)]);
    for (one, at) in [(&pods, 1), (&services, 2), (&pods, 3)] {
        store
            .pin(&session.id, one, Timestamp::new(at))
            .await
            .unwrap();
    }
    let kept = store.pins_of(&session.id).await.unwrap();
    assert_eq!(kept, [pods.clone(), services.clone()]);
    store.unpin(&session.id, &pods).await.unwrap();
    assert_eq!(store.pins_of(&session.id).await.unwrap(), [services]);
    store.remove(&session.id).await.unwrap();
    assert!(store.pins_of(&session.id).await.unwrap().is_empty());
}

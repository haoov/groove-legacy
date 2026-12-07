//! A maintenance task's alerts card on the Overview.

use groove_controllers::{AppState, Command, alert};
use groove_types::{Alert, AlertSession, SessionId, Timestamp};

use super::overviewed;
use crate::hit::Target;
use crate::tests::{app, drawn, hit};

fn firing(key: &str, priority: &str) -> Alert {
    Alert {
        id: key.into(),
        title: format!("{key} is firing"),
        description: format!("The {key} job failed three times."),
        dedup_key: key.into(),
        source_url: Some("https://grafana.example.com/d/1".into()),
        priority: Some(priority.into()),
        cluster: Some("prod-eu".into()),
        namespace: Some("velero".into()),
        environment: Some("Production".into()),
        created_at: Timestamp::new(0),
    }
}

/// The fixture's session marked as maintenance, two alerts read.
fn maintaining() -> AppState {
    let mut app = app();
    let open = app
        .session
        .get_mut(&SessionId::new("a"))
        .expect("the fixture's session");
    open.state.maintenance = true;
    app.alert.firing = vec![firing("velero", "Critical"), firing("disk", "Warning")];
    app.alert.read_at = Some(Timestamp::now());
    app
}

fn alerted(key: &str) -> AlertSession {
    AlertSession {
        session: SessionId::new("a"),
        from: SessionId::new("a"),
        dedup_key: key.into(),
        title: format!("{key} is firing"),
        priority: None,
        cluster: None,
        namespace: None,
    }
}

fn says(texts: &[String], said: &str) -> bool {
    texts.iter().any(|one| one.contains(said))
}

#[test]
fn a_maintenance_task_s_overview_lists_its_alerts_the_worst_first_with_where_they_fire() {
    let app = maintaining();
    let (texts, _) = drawn(&app, &overviewed());
    for said in [
        "1 critical",
        "1 warning",
        "CRITICAL",
        "velero is firing",
        "prod-eu",
        "INVESTIGATE",
    ] {
        assert!(says(&texts, said), "{said}: {texts:?}");
    }
    let at = |said: &str| texts.iter().position(|one| one == said);
    assert!(
        at("velero is firing") < at("disk is firing"),
        "the critical first"
    );

    let mut plain = app;
    plain
        .session
        .get_mut(&SessionId::new("a"))
        .unwrap()
        .state
        .maintenance = false;
    let (texts, _) = drawn(&plain, &overviewed());
    assert!(!says(&texts, "velero is firing"), "no card off maintenance");
}

#[test]
fn investigate_opens_the_alert_s_session_and_once_it_has_one_open_goes_to_it() {
    let mut app = maintaining();
    let mut ui = overviewed();
    let asked = hit(&Target::Investigate("velero".into()), &mut ui, &app);
    let investigate = alert::Command::Investigate {
        from: SessionId::new("a"),
        dedup_key: "velero".into(),
    };
    assert_eq!(asked, vec![Command::Alert(investigate)]);

    app.session.get_mut(&SessionId::new("a")).unwrap().alerted = vec![alerted("velero")];
    let (texts, _) = drawn(&app, &ui);
    assert!(says(&texts, "OPEN"), "{texts:?}");
}

#[test]
fn a_click_on_an_alert_unfolds_its_description_and_source_and_a_second_folds_it() {
    let app = maintaining();
    let mut ui = overviewed();
    let (texts, _) = drawn(&app, &ui);
    assert!(!says(&texts, "failed three times"), "folded at first");
    hit(&Target::AlertRow("disk".into()), &mut ui, &app);
    let (texts, hits) = drawn(&app, &ui);
    assert!(
        says(&texts, "The disk job failed three times."),
        "{texts:?}"
    );
    assert!(says(&texts, "grafana.example.com"), "{texts:?}");
    let link = Target::Link("https://grafana.example.com/d/1".into());
    assert!(hits.rect_of(&link).is_some(), "the source opens");
    hit(&Target::AlertRow("disk".into()), &mut ui, &app);
    let (texts, _) = drawn(&app, &ui);
    assert!(!says(&texts, "failed three times"));
}

#[test]
fn a_failed_read_says_why_and_offers_the_login() {
    let mut app = maintaining();
    app.alert.failed = Some("incident.io: 401 Unauthorized".into());
    let (texts, hits) = drawn(&app, &overviewed());
    for said in ["read failed", "401 Unauthorized", "LOG IN"] {
        assert!(says(&texts, said), "{said}: {texts:?}");
    }
    assert!(hits.rect_of(&Target::SettingsIncLogin).is_some());
}

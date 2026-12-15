//! `ns` on the `?` line: every held `context/namespace`, then the contexts not held.

use groove_controllers::session::Command as Session;
use groove_controllers::{AppState, Command};
use groove_types::{Attached, SessionId};

use crate::Ui;
use crate::finder::line;
use crate::input::{Key, Modifiers};
use crate::tests::{ALT, full_app, press, typed};
use crate::views::session::resources::ScopeLine;

fn on(context: &str, namespace: Option<&str>) -> Attached {
    Attached {
        context: context.into(),
        namespace: namespace.map(str::to_string),
    }
}

/// `hub` and `staging` added to Groove; the session holds `pairs`; staging lists three namespaces.
fn holding(pairs: Vec<Attached>) -> AppState {
    let mut app = full_app();
    let config = r#"{ "git": { "worktree_root": "~/code" } }"#;
    app.config.config = Some(serde_json::from_str(config).expect("a config"));
    app.config.add_cluster("hub");
    app.config.add_cluster("staging");
    let names = ["shop", "cnpg", "monitoring"].map(String::from).to_vec();
    app.cluster.store.set_namespaces("staging", names);
    let open = app
        .session
        .get_mut(&SessionId::new("a"))
        .expect("the fixture's session");
    open.clusters = pairs;
    app
}

/// The names of the rows the line lists.
fn labels(app: &AppState, ui: &Ui) -> Vec<String> {
    let rows = line::rows(app, &ui.recent, &ui.agent.find.text());
    rows.into_iter().map(|one| one.name).collect()
}

/// The pairs the list reads.
fn held(app: &AppState, ui: &Ui) -> Vec<String> {
    let open = app.session.selected().expect("the session");
    let pairs = crate::views::session::resources::scope::held(open, &ui.session.resources);
    let label = |pair: &Attached| ScopeLine::Namespace(pair.clone()).label();
    pairs.iter().map(label).collect()
}

#[test]
fn alt_n_lists_every_held_namespace_then_the_contexts_not_held() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    assert_eq!(ui.agent.find.text(), "ns ");
    let all = [
        "staging/*",
        "staging/shop",
        "staging/cnpg",
        "staging/monitoring",
        "hub",
    ];
    assert_eq!(labels(&app, &ui), all);
}

#[test]
fn a_query_finds_a_namespace_across_its_context_and_its_name_and_shows_it_alone() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("stag/np", &mut ui, &app);
    assert_eq!(labels(&app, &ui), ["staging/cnpg"]);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let agent = Some(crate::views::session::agent_pane::Band::Agent);
    assert_eq!(ui.input(), agent, "a pick turns the band back");
    assert_eq!(ui.session.view, crate::views::session::View::KUBERNETES);
    assert_eq!(held(&app, &ui), ["staging/cnpg"]);
}

#[test]
fn enter_on_a_known_context_attaches_it_whole_and_goes_on_to_its_namespaces() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("hub", &mut ui, &app);
    let attached = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let attach = Session::AttachCluster {
        session: SessionId::new("a"),
        attached: on("hub", None),
    };
    let listed = Command::Cluster(groove_controllers::cluster::Command::ListNamespaces {
        context: "hub".into(),
    });
    assert!(
        attached.starts_with(&[Command::Session(attach), listed]),
        "{attached:?}"
    );
    assert_eq!(ui.agent.find.text(), "ns hub/");
}

#[test]
fn a_context_held_by_its_namespaces_offers_those_alone() {
    let app = holding(vec![
        on("staging", Some("shop")),
        on("staging", Some("cnpg")),
    ]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("staging/", &mut ui, &app);
    assert_eq!(labels(&app, &ui), ["staging/shop", "staging/cnpg"]);
}

#[test]
fn a_namespace_picked_comes_back_first_under_recent() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("staging/monitoring", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    press(Key::Char('n'), ALT, &mut ui, &app);
    assert_eq!(
        labels(&app, &ui).first().map(String::as_str),
        Some("staging/monitoring")
    );
}

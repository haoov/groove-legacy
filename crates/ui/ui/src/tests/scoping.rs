//! CLUSTER in the finder: the contexts at the left, the namespaces of the one held at the right.

use groove_controllers::session::Command as Session;
use groove_controllers::{AppState, Command};
use groove_types::{Attached, SessionId};

use crate::finder::Source;
use crate::input::{Key, Modifiers};
use crate::tests::{ALT, full_app, press, typed};
use crate::views::session::resources::ScopeLine;
use crate::{Overlay, Ui};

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

fn finder(ui: &Ui) -> &crate::finder::Finder {
    match &ui.overlay {
        Some(Overlay::Finder(one)) => one,
        _ => panic!("the finder"),
    }
}

/// The labels of the column the cursor stands in.
fn labels(app: &AppState, ui: &Ui) -> Vec<String> {
    finder(ui)
        .hits(app)
        .into_iter()
        .map(|one| one.label)
        .collect()
}

/// The pairs the list reads.
fn held(app: &AppState, ui: &Ui) -> Vec<String> {
    let open = app.session.selected().expect("the session");
    let pairs = crate::views::session::resources::scope::held(open, &ui.session.resources);
    let label = |pair: &Attached| ScopeLine::Namespace(pair.clone()).label();
    pairs.iter().map(label).collect()
}

#[test]
fn alt_n_opens_cluster_on_every_context_settings_knows_and_again_closes_it() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    assert_eq!(finder(&ui).source, Source::Cluster);
    assert_eq!(labels(&app, &ui), ["hub", "staging"], "in Settings' order");
    press(Key::Char('n'), ALT, &mut ui, &app);
    assert!(ui.overlay.is_none());
}

#[test]
fn enter_on_a_namespace_shows_it_alone_and_space_adds_one() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    assert!(!finder(&ui).side, "on the contexts");
    typed("staging", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(finder(&ui).side, "on its namespaces");
    let names = labels(&app, &ui);
    assert!(names.contains(&"cnpg".to_string()), "{names:?}");
    typed("cnpg", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(ui.overlay.is_none(), "shown alone, the box shuts");
    assert_eq!(ui.session.mode, crate::views::session::Mode::Kubernetes);
    assert_eq!(held(&app, &ui), ["staging/cnpg"]);
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("staging", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    typed("shop", &mut ui, &app);
    press(Key::Char(' '), Modifiers::default(), &mut ui, &app);
    assert_eq!(held(&app, &ui), ["staging/cnpg", "staging/shop"]);
    assert!(
        matches!(ui.overlay, Some(Overlay::Finder(_))),
        "space keeps it"
    );
}

#[test]
fn the_arrows_cross_between_the_contexts_and_the_namespaces_of_the_one_held() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    press(Key::Right, Modifiers::default(), &mut ui, &app);
    assert!(
        !finder(&ui).side,
        "hub is not shown: no namespaces to cross to"
    );
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    let ctrl = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    press(Key::Char('l'), ctrl, &mut ui, &app);
    assert!(finder(&ui).side, "ctrl+l crosses as the right arrow does");
    assert_eq!(finder(&ui).context(&app).as_deref(), Some("staging"));
    press(Key::Char('h'), ctrl, &mut ui, &app);
    assert!(!finder(&ui).side);
}

#[test]
fn enter_on_a_known_context_attaches_it_whole() {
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
    assert_eq!(
        attached,
        [Command::Session(attach), listed],
        "and its namespaces asked for"
    );
}

#[test]
fn a_context_held_by_its_namespaces_offers_those_alone() {
    let app = holding(vec![
        on("staging", Some("shop")),
        on("staging", Some("cnpg")),
    ]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("staging", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(labels(&app, &ui), ["shop", "cnpg"]);
}

#[test]
fn space_shows_a_context_whole_or_lets_go_of_one_shown() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    let shown = press(Key::Char(' '), Modifiers::default(), &mut ui, &app);
    let attach = Session::AttachCluster {
        session: SessionId::new("a"),
        attached: on("hub", None),
    };
    assert_eq!(shown[0], Command::Session(attach));
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    let gone = press(Key::Char(' '), Modifiers::default(), &mut ui, &app);
    let detach = Session::DetachCluster {
        session: SessionId::new("a"),
        attached: on("staging", None),
    };
    assert_eq!(gone, [Command::Session(detach)]);
    assert!(
        matches!(ui.overlay, Some(Overlay::Finder(_))),
        "the box stays"
    );
}

#[test]
fn enter_on_a_filtered_context_crosses_to_its_namespaces_with_the_input_cleared() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("stag", &mut ui, &app);
    let crossed = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(crossed.is_empty(), "staging is shown already: {crossed:?}");
    assert!(finder(&ui).side);
    assert_eq!(finder(&ui).context(&app).as_deref(), Some("staging"));
    assert_eq!(finder(&ui).query.text(), "", "the filter cleared");
    assert!(labels(&app, &ui).contains(&"cnpg".to_string()));

    press(Key::Left, Modifiers::default(), &mut ui, &app);
    typed("hub", &mut ui, &app);
    let shown = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let attach = Session::AttachCluster {
        session: SessionId::new("a"),
        attached: on("hub", None),
    };
    assert_eq!(
        shown[0],
        Command::Session(attach),
        "a context not shown is shown first"
    );
    assert_eq!(finder(&ui).context(&app).as_deref(), Some("hub"));
}

#[test]
fn a_namespace_picked_comes_back_first_under_recent() {
    let app = holding(vec![on("staging", None)]);
    let mut ui = Ui::default();
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("staging", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    typed("monitoring", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    press(Key::Char('n'), ALT, &mut ui, &app);
    typed("staging", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(
        labels(&app, &ui).first().map(String::as_str),
        Some("monitoring")
    );
}

//! A value of an object's tab, copied by a click.

use groove_controllers::Command;
use groove_controllers::cluster::Command as Cluster;

use super::fixture::{crashing, lands, link, opened};
use super::{kind, pods};
use crate::hit::Target;
use crate::tests::drawn;
use crate::tests::{click, window};
use crate::views::session::resources::Link;

#[test]
fn a_click_on_a_value_copies_it() {
    let (mut app, mut ui) = opened();
    lands(&mut app, &link("api-0", pods()).key(), vec![crashing()]);
    let (_, hits) = drawn(&app, &ui);
    let ip = Target::ResourceCopy("10.2.4.118".into(), None);
    let asked = click(hits.rect_of(&ip).expect("the pod ip"), &mut ui, &app, &hits);
    let copy = Cluster::CopyValue {
        text: "10.2.4.118".into(),
    };
    assert_eq!(asked, [Command::Cluster(copy)]);
}

#[test]
fn a_click_on_a_link_copies_it_and_a_ctrl_click_opens_its_object() {
    let (mut app, mut ui) = opened();
    let nodes = kind("", "Node", "nodes", false);
    let mut kinds = app.cluster.store.kinds("staging").expect("kinds").to_vec();
    kinds.push(nodes.clone());
    app.cluster.store.set_kinds("staging", kinds);
    lands(&mut app, &link("api-0", pods()).key(), vec![crashing()]);
    let node = Link {
        namespace: None,
        ..link("node-2", nodes)
    };
    let opens = crate::views::session::resources::Opens::Object(node.clone());
    let target = Target::ResourceCopy("node-2".into(), Some(Box::new(opens)));
    let (_, hits) = drawn(&app, &ui);
    let at = hits.rect_of(&target).expect("the node copies");
    let asked = click(at, &mut ui, &app, &hits);
    let copy = Cluster::CopyValue {
        text: "node-2".into(),
    };
    assert_eq!(asked, [Command::Cluster(copy)]);
    assert_eq!(
        ui.session.resources.opened.len(),
        1,
        "a click opens nothing"
    );
    let ctrl = crate::input::Modifiers {
        ctrl: true,
        ..Default::default()
    };
    let press = crate::input::Input::Press {
        x: at.x + 1.0,
        y: at.y + at.h / 2.0,
        mods: ctrl,
    };
    crate::input::handle(press, &mut ui, &app, &hits, window());
    let shown = ui.session.resources.tab().map(|one| &one.link);
    assert_eq!(shown, Some(&node), "a ctrl+click opens the node");
}

//! An object's tab builds its rows again only when something it reads changes.

use groove_controllers::AppState;
use groove_controllers::cluster_service::{Batch, Delta, Followed};

use super::fixture::{base, crashing, lands, link, opened};
use super::{key, pods, row};
use crate::Ui;
use crate::views::session::resources::sheets_laid;

/// How many times one frame built the tab's rows.
fn built(app: &AppState, ui: &Ui) -> usize {
    let metrics = crate::tests::metrics(1920, 1440, 1.0);
    let before = sheets_laid();
    _ = crate::view(app, ui, metrics, &mut groove_gfx::Fonts::embedded());
    sheets_laid() - before
}

#[test]
fn a_change_to_another_object_builds_nothing_of_the_tab_shown() {
    let (mut app, ui) = opened();
    lands(
        &mut app,
        &link("api-0", pods()).key(),
        vec![base("shop/api-0", "api-0")],
    );
    assert_eq!(built(&app, &ui), 1, "the first frame builds the rows");
    let other = link("web-0", pods()).key();
    let store = &mut app.cluster.store;
    store.follows.lease(&other, "elsewhere");
    let web = Followed::Reset(vec![base("shop/web-0", "web-0")]);
    store.follows.apply(&other, web);
    let put = Delta::Put(row("web-1", "shop", "Running"));
    store.apply(&key("staging", Some("shop")), Batch::Changes(vec![put]));
    assert_eq!(built(&app, &ui), 0);
    lands(&mut app, &link("api-0", pods()).key(), vec![crashing()]);
    assert_eq!(built(&app, &ui), 1, "a change to the object builds again");
    assert_eq!(built(&app, &ui), 0);
}

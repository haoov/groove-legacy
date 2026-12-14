use groove_controllers::AppState;
use groove_gfx::Fonts;

use crate::layout::Layout;
use crate::tests::{full_app, window};
use crate::{Ui, view};

fn at(tick: u64) -> groove_ui_kit::base::ctx::Metrics {
    let mut metrics = window();
    metrics.tick = tick;
    metrics
}

fn configured(still: bool) -> AppState {
    let mut app = crate::tests::agent::sourced(full_app(), true, true);
    let mut config = app.config.config.clone().expect("a config");
    config.ui.reduce_motion = still;
    app.config.config = Some(config);
    app
}

#[test]
fn a_fold_stands_at_once() {
    let app = configured(false);
    let mut ui = Ui::default();
    ui.animate(&app, 0);
    ui.session.folded = true;
    ui.animate(&app, 1000);
    assert!(!ui.motion.moving(1001), "no frames asked for");
    assert_eq!(
        Layout::of(at(1001), &ui).sidebar.h,
        at(1001).tokens().bar,
        "the sidebar stands folded to its head"
    );
}

#[test]
fn with_reduced_motion_a_menu_stands_at_once() {
    let app = configured(true);
    let mut ui = Ui::default();
    ui.animate(&app, 0);
    ui.overlay = Some(crate::Overlay::Menu(menu()));
    ui.animate(&app, 1000);
    assert!(!ui.motion.moving(1001));
}

#[test]
fn a_menu_fades_in_as_it_opens_then_stands_whole() {
    let app = configured(false);
    let mut ui = Ui::default();
    ui.animate(&app, 0);
    ui.overlay = Some(crate::Overlay::Menu(menu()));
    ui.animate(&app, 1000);
    let faded = |tick: u64| {
        let (frame, _) = view(&app, &ui, at(tick), &mut Fonts::embedded());
        let glass = frame.layers().iter().filter(|one| !one.glass.is_empty());
        glass.map(|one| one.fade).fold(0.0, f32::max)
    };
    let early = faded(1030);
    assert!(early > 0.0 && early < 1.0, "part way in: {early}");
    assert_eq!(faded(1140), 0.0, "whole once it has appeared");
}

fn menu() -> crate::Menu {
    crate::Menu {
        at: (200.0, 200.0),
        corner: crate::Corner::TopLeft,
        of: crate::Of::LogRanges,
    }
}

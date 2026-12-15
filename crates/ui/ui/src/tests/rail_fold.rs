//! The rail's panel: folded to its head by a click on it, its SESSIONS and FEED tabs, its chord.

use groove_gfx::Fonts;

use crate::hit::Target;
use crate::input::Key;
use crate::layout::{Edge, Layout};
use crate::tests::{ALT, click, full_app, press, window};
use crate::{Ui, view};

fn clicked(target: Target, ui: &mut Ui, app: &groove_controllers::AppState) {
    let (_, hits) = view(app, ui, window(), &mut Fonts::embedded());
    let mut rect = hits.rect_of(&target).expect("the target");
    if target == Target::RailFold {
        let plus = hits.rect_of(&Target::NewExplorer).expect("the +");
        rect = groove_gfx::Rect::new(plus.x - 2.0, rect.y, 1.0, rect.h);
    }
    let acted = click(rect, ui, app, &hits);
    assert!(acted.is_empty(), "it only folds or switches: {acted:?}");
}

#[test]
fn a_click_on_the_rail_s_head_folds_the_panel_to_it_and_a_second_opens_it() {
    let app = full_app();
    let mut ui = Ui::default();
    let open = Layout::of(window(), &ui);
    clicked(Target::RailFold, &mut ui, &app);
    assert!(ui.rail.stowed);
    let folded = Layout::of(window(), &ui);
    assert_eq!(folded.sessions.h, window().tokens().bar, "the head alone");
    assert_eq!(folded.sessions.y, open.sessions.y, "where it stood");
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let row = Target::Session(groove_types::SessionId::new("a"));
    assert!(hits.rect_of(&row).is_none(), "no session row");

    clicked(Target::RailFold, &mut ui, &app);
    assert!(!ui.rail.stowed);
    assert_eq!(Layout::of(window(), &ui), open, "opened as it was");
}

#[test]
fn the_feed_tab_shows_the_feed_in_the_panel_and_the_sessions_tab_brings_them_back() {
    let app = full_app();
    let mut ui = Ui::default();
    let row = Target::Session(groove_types::SessionId::new("a"));
    clicked(Target::RailTab(true), &mut ui, &app);
    assert!(ui.rail.feeding);
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(hits.rect_of(&row).is_none(), "the feed in their place");
    clicked(Target::RailTab(false), &mut ui, &app);
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(hits.rect_of(&row).is_some(), "the sessions again");
}

#[test]
fn the_rail_s_chord_opens_the_rail_with_the_keys_then_folds_it_whatever_its_tab() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.rail.stowed = true;
    ui.rail.feeding = true;
    press(Key::Char('r'), ALT, &mut ui, &app);
    assert!(!ui.rail.stowed, "open");
    assert!(ui.rail.feeding, "on the tab it had");
    assert_eq!(ui.focus, crate::Focus::Rail);
    press(Key::Char('r'), ALT, &mut ui, &app);
    assert!(ui.rail.stowed, "folded");
    assert!(ui.rail.feeding, "its tab kept");
    assert_eq!(ui.focus, crate::Focus::Middle);
}

#[test]
fn with_the_rail_folded_the_agent_takes_the_whole_width() {
    let app = full_app();
    let mut ui = Ui::default();
    let open = Layout::of(window(), &ui);
    ui.rail.stowed = true;
    let folded = Layout::of(window(), &ui);
    assert_eq!(folded.agent.x, folded.sessions.x, "from the rail's column");
    assert_eq!(
        folded.agent.right(),
        open.agent.right(),
        "to where it ended"
    );
    assert_eq!(folded.agent.y, open.agent.y, "its head stands over it");
    assert_eq!(
        (folded.manual.x, folded.manual.w),
        (folded.agent.x, folded.agent.w),
        "the command line takes the width too"
    );

    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        hits.rect_of(&Target::Split(Edge::Rail)).is_none(),
        "the rail's edge is gone"
    );
    let x = folded.agent.x + folded.agent.w / 8.0;
    let y = folded.agent.y + folded.agent.h / 2.0;
    assert!(x < open.rail.right(), "inside the rail's column");
    assert!(
        matches!(hits.at(x, y), Some(Target::Agent | Target::Chat)),
        "the agent's pane answers there"
    );
}

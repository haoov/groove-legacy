//! The middle as a tree of panes: cut, closed, walked, a hairline moved, kept with its session.

use groove_controllers::AppState;
use groove_gfx::Fonts;
use groove_types::SessionId;

use crate::Focus;
use crate::hit::{Hits, Target};
use crate::input::{Key, Modifiers};
use crate::panes::Pane;
use crate::tests::chat::{chat_ui, talking};
use crate::tests::{press, window};
use crate::views::session::{Surface, View};

fn alt(shift: bool) -> Modifiers {
    Modifiers {
        alt: true,
        shift,
        ..Modifiers::default()
    }
}

fn hits(app: &AppState, ui: &crate::Ui) -> Hits {
    crate::view(app, ui, window(), &mut Fonts::embedded()).1
}

fn on_overview() -> (AppState, crate::Ui) {
    let app = talking(Vec::new());
    let mut ui = chat_ui();
    ui.session.view = View::Overview;
    ui.focus = Focus::Middle;
    ui.settle(&app);
    (app, ui)
}

fn share(ui: &crate::Ui) -> f32 {
    match &ui.session.panes {
        Pane::Cut(cut) => cut.share,
        _ => panic!("split"),
    }
}

#[test]
fn alt_dash_and_alt_bar_cut_the_pane_with_the_keys_and_alt_x_closes_it() {
    let (app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    assert_eq!(ui.session.shown(), [View::Overview, View::Agent]);
    let drawn = hits(&app, &ui);
    let pane = |view| drawn.rect_of(&Target::Half(view)).expect("a pane");
    let (top, bottom) = (pane(View::Overview), pane(View::Agent));
    assert!(
        top.bottom() <= bottom.y && top.x == bottom.x,
        "one under the other"
    );

    press(Key::Char('|'), alt(false), &mut ui, &app);
    let shown = ui.session.shown();
    assert_eq!(shown.len(), 3, "the top pane cut again: {shown:?}");
    let drawn = hits(&app, &ui);
    let pane = |view| drawn.rect_of(&Target::Half(view)).expect("a pane");
    let (left, right, under) = (pane(shown[0]), pane(shown[1]), pane(View::Agent));
    assert!(left.right() <= right.x && left.y == right.y, "beside it");
    assert!(
        right.bottom() <= under.y,
        "both over the first cut's other pane"
    );

    press(Key::Char('x'), alt(false), &mut ui, &app);
    assert_eq!(ui.session.shown(), [shown[1], View::Agent]);
    assert_eq!(ui.session.view, shown[1], "the keys to the pane beside");
}

#[test]
fn alt_shift_hjkl_walks_the_keys_between_panes_and_ctrl_alt_moves_the_hairline() {
    let (app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    press(Key::Char('j'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.view, View::Agent, "the pane below has the keys");
    assert_eq!(
        ui.session.shown(),
        [View::Overview, View::Agent],
        "in place"
    );
    press(Key::Char('j'), alt(true), &mut ui, &app);
    assert_eq!(
        ui.focus,
        crate::Focus::Drawer,
        "the terminal under the panes"
    );
    press(Key::Char('k'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.view, View::Agent, "back to the pane above it");
    press(Key::Char('k'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.view, View::Overview);

    let before = share(&ui);
    let ctrl_alt = Modifiers {
        ctrl: true,
        alt: true,
        shift: false,
    };
    press(Key::Char('j'), ctrl_alt, &mut ui, &app);
    assert!(share(&ui) > before, "the hairline goes down");
}

#[test]
fn ctrl_alt_shift_hjkl_swaps_the_pane_with_the_keys_and_the_keys_follow_it() {
    let (app, mut ui) = on_overview();
    press(Key::Char('|'), alt(false), &mut ui, &app);
    assert_eq!(ui.session.shown(), [View::Overview, View::Agent]);
    let all = Modifiers {
        ctrl: true,
        alt: true,
        shift: true,
    };
    press(Key::Char('l'), all, &mut ui, &app);
    assert_eq!(ui.session.shown(), [View::Agent, View::Overview], "swapped");
    assert_eq!(ui.session.view, View::Overview, "the keys moved with it");
    press(Key::Char('l'), all, &mut ui, &app);
    assert_eq!(
        ui.session.shown(),
        [View::Agent, View::Overview],
        "no pane further"
    );
    press(Key::Char('h'), all, &mut ui, &app);
    assert_eq!(ui.session.shown(), [View::Overview, View::Agent], "back");
}

#[test]
fn in_a_split_inside_a_split_the_keys_go_to_the_nearest_pane_that_way() {
    let (app, mut ui) = on_overview();
    press(Key::Char('|'), alt(false), &mut ui, &app);
    press(Key::Char('l'), alt(true), &mut ui, &app);
    press(Key::Char('-'), alt(false), &mut ui, &app);
    let shown = ui.session.shown();
    let [left, top, bottom] = shown[..] else {
        panic!("three panes: {shown:?}");
    };
    assert_eq!((left, top), (View::Overview, View::Agent));
    press(Key::Char('j'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.view, bottom, "down the right column");
    press(Key::Char('h'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.view, left, "the tall pane at the left");
    press(Key::Char('l'), alt(true), &mut ui, &app);
    assert!(
        [top, bottom].contains(&ui.session.view),
        "back to the right column"
    );
    assert_eq!(ui.session.shown(), shown, "every pane in place");
}

#[test]
fn a_tab_of_another_pane_takes_the_keys_and_any_other_replaces_the_pane_with_them() {
    let (app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    ui.session.pick(View::Agent);
    assert_eq!(ui.session.shown(), [View::Overview, View::Agent]);
    assert_eq!(ui.session.view, View::Agent);
    ui.session.pick(View::Diff);
    assert_eq!(ui.session.shown(), [View::Overview, View::Diff]);
    ui.session.pick(View::Overview);
    ui.session.pick(View::Files);
    assert_eq!(
        ui.session.shown(),
        [View::Files, View::Diff],
        "two code views share"
    );
}

#[test]
fn the_diff_and_its_file_draw_side_by_side_each_on_its_own_surface() {
    let app = crate::tests::diff::opened();
    let mut ui = crate::Ui::default();
    (ui.session.view, ui.focus) = (View::Diff, Focus::Middle);
    ui.session
        .split(true, &[View::Diff, View::Files, View::Agent]);
    ui.session.pick(View::Agent);
    ui.session.pick(View::Files);
    assert_eq!(ui.session.shown(), [View::Diff, View::Files]);
    let drawn = hits(&app, &ui);
    let diff = drawn.code_rect(Surface::Diff).expect("the diff's rows");
    let file = drawn.code_rect(Surface::File).expect("the file's rows");
    assert!(
        diff.right() <= file.x,
        "the diff at the left, the file at the right"
    );
    crate::tests::pressed(diff.x + 4.0, diff.y + 4.0, &mut ui, &app, &drawn);
    assert_eq!(
        ui.session.view,
        View::Diff,
        "a press on the diff gives it the keys"
    );
    assert_eq!(ui.session.surface(), Surface::Diff);
}

#[test]
fn a_press_in_a_pane_gives_it_the_keys_and_a_session_keeps_its_panes() {
    let (mut app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    let drawn = hits(&app, &ui);
    let below = drawn
        .rect_of(&Target::Half(View::Agent))
        .expect("the pane below");
    crate::tests::pressed(below.x + 4.0, below.y + 4.0, &mut ui, &app, &drawn);
    assert_eq!(ui.session.view, View::Agent);

    app.session.selected = Some(SessionId::new("b"));
    ui.settle(&app);
    assert!(!ui.session.is_split(), "another session stands whole");
    app.session.selected = Some(SessionId::new("a"));
    ui.settle(&app);
    assert_eq!(ui.session.shown(), [View::Overview, View::Agent]);
    assert_eq!(
        ui.session.view,
        View::Agent,
        "back with its keys where they were"
    );
}

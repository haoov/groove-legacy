//! The middle split in two: opened and joined by key, the keys walked between the halves,
//! the hairline moved, and the split kept with its session.

use groove_controllers::AppState;
use groove_gfx::Fonts;
use groove_types::SessionId;

use crate::Focus;
use crate::hit::{Hits, Target};
use crate::input::{Key, Modifiers};
use crate::tests::chat::{chat_ui, talking};
use crate::tests::{press, window};
use crate::views::session::Mode;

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
    ui.session.mode = Mode::Overview;
    ui.focus = Focus::Workspace;
    ui.settle(&app);
    (app, ui)
}

#[test]
fn alt_dash_splits_under_alt_bar_beside_and_the_same_chord_joins() {
    let (app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    assert_eq!(ui.session.order(), Some((Mode::Overview, Mode::Agent)));
    let drawn = hits(&app, &ui);
    let half = |mode| drawn.rect_of(&Target::Half(mode)).expect("a half");
    let (top, bottom) = (half(Mode::Overview), half(Mode::Agent));
    assert!(
        top.bottom() <= bottom.y && top.x == bottom.x,
        "one under the other"
    );

    press(Key::Char('|'), alt(false), &mut ui, &app);
    let drawn = hits(&app, &ui);
    let half = |mode| drawn.rect_of(&Target::Half(mode)).expect("a half");
    let (left, right) = (half(Mode::Overview), half(Mode::Agent));
    assert!(
        left.right() <= right.x && left.y == right.y,
        "turned beside"
    );

    press(Key::Char('|'), alt(false), &mut ui, &app);
    assert_eq!(ui.session.halves, None, "the same chord joins");
    assert_eq!(ui.session.mode, Mode::Overview);
}

#[test]
fn alt_shift_hjkl_walks_the_keys_between_halves_and_ctrl_alt_moves_the_hairline() {
    let (app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    press(Key::Char('j'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.mode, Mode::Agent, "the half below has the keys");
    assert_eq!(
        ui.session.order(),
        Some((Mode::Overview, Mode::Agent)),
        "in place"
    );
    press(Key::Char('j'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.mode, Mode::Agent, "nothing further down");
    press(Key::Char('k'), alt(true), &mut ui, &app);
    assert_eq!(ui.session.mode, Mode::Overview);

    let share = |ui: &crate::Ui| ui.session.halves.expect("split").share;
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
fn a_tab_of_the_other_half_takes_the_keys_and_two_code_modes_never_share() {
    let (app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    ui.session.pick(Mode::Agent);
    assert_eq!(ui.session.order(), Some((Mode::Overview, Mode::Agent)));
    assert_eq!(ui.session.mode, Mode::Agent);
    ui.session.pick(Mode::Diff);
    assert_eq!(ui.session.order(), Some((Mode::Overview, Mode::Diff)));
    ui.session.pick(Mode::Overview);
    ui.session.pick(Mode::Files);
    assert_eq!(
        ui.session.halves, None,
        "Files and the Diff share one code surface"
    );
    assert_eq!(ui.session.mode, Mode::Files);
}

#[test]
fn a_press_in_a_half_gives_it_the_keys_and_a_session_keeps_its_split() {
    let (mut app, mut ui) = on_overview();
    press(Key::Char('-'), alt(false), &mut ui, &app);
    let drawn = hits(&app, &ui);
    let below = drawn
        .rect_of(&Target::Half(Mode::Agent))
        .expect("the half below");
    crate::tests::pressed(below.x + 4.0, below.y + 4.0, &mut ui, &app, &drawn);
    assert_eq!(ui.session.mode, Mode::Agent);

    app.session.selected = Some(SessionId::new("b"));
    ui.settle(&app);
    assert_eq!(ui.session.halves, None, "another session stands whole");
    app.session.selected = Some(SessionId::new("a"));
    ui.settle(&app);
    assert_eq!(ui.session.order(), Some((Mode::Overview, Mode::Agent)));
    assert_eq!(
        ui.session.mode,
        Mode::Agent,
        "back with its keys where they were"
    );
}

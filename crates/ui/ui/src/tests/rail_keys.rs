//! The rail from the keyboard and under a carried row: a stop a session, its section's heading, the feed.

use groove_controllers::{Command, session};
use groove_types::{Section, SessionId};

use super::feed::{fed, on_feed, runs};
use super::rail_drag::{four, row};
use crate::hit::Target;
use crate::input::{Key, Modifiers};
use crate::tests::{drag_at, drawn, press, pressed};
use crate::views::grid::Pane;
use crate::views::rail::SessionsPane;
use crate::{Focus, Ui};

const PLAIN: Modifiers = Modifiers {
    ctrl: false,
    shift: false,
    alt: false,
};

fn select(id: &str) -> Vec<Command> {
    let session = SessionId::new(id);
    vec![Command::Session(session::Command::Select { session })]
}

#[test]
fn j_steps_over_a_session_s_own_lines_and_k_holds_its_section_s_heading_which_space_folds() {
    let mut app = four();
    app.session.selected = Some(SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    assert_eq!(press(Key::Char('j'), PLAIN, &mut ui, &app), select("b"));
    app.session.selected = Some(SessionId::new("d"));
    assert!(press(Key::Char('k'), PLAIN, &mut ui, &app).is_empty());
    press(Key::Char(' '), PLAIN, &mut ui, &app);
    assert!(
        ui.rail.shut.holds(Section::Active),
        "space folds the heading held"
    );
}

#[test]
fn the_session_held_stays_held_when_one_opens_above_it() {
    let mut app = four();
    app.session.selected = Some(SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    drawn(&app, &ui);
    app.session
        .open
        .push(crate::tests::open("z", "Zeta").into());
    drawn(&app, &ui);
    assert_eq!(press(Key::Char('k'), PLAIN, &mut ui, &app), select("d"));
    assert_eq!(press(Key::Char('j'), PLAIN, &mut ui, &app), select("b"));
}

#[test]
fn a_carried_row_fades_and_marks_the_row_it_would_land_over() {
    let app = four();
    let mut ui = Ui::default();
    let (_, hits) = drawn(&app, &ui);
    let (delta, beta) = (row(&hits, "d"), row(&hits, "b"));
    let x = delta.x + delta.w / 2.0;
    pressed(x, delta.y + delta.h / 2.0, &mut ui, &app, &hits);
    drag_at(x, beta.bottom(), &mut ui, &app, &hits);
    let marks = SessionsPane::marks(&app, &ui);
    let alpha = Target::Session(SessionId::new("a"));
    assert_eq!(marks.drop, Some((alpha, false)), "over a, under b");
    assert_eq!(marks.ghost, Some(Target::Session(SessionId::new("d"))));
}

#[test]
fn on_the_feed_j_holds_a_line_and_enter_takes_the_user_to_its_session() {
    let app = fed();
    let mut ui = Ui {
        focus: Focus::Rail,
        ..on_feed()
    };
    assert!(press(Key::Char('j'), PLAIN, &mut ui, &app).is_empty());
    let opened = press(Key::Enter, PLAIN, &mut ui, &app);
    let session = SessionId::new("b");
    assert_eq!(
        opened,
        [Command::Session(session::Command::Open { session })]
    );
}

#[test]
fn space_on_a_folded_run_of_the_feed_opens_it() {
    let app = runs();
    let mut ui = Ui {
        focus: Focus::Rail,
        ..on_feed()
    };
    press(Key::Char('j'), PLAIN, &mut ui, &app);
    press(Key::Char(' '), PLAIN, &mut ui, &app);
    let newest = groove_types::Timestamp::new(70);
    assert_eq!(ui.rail.open.map(|one| one.newest), Some(newest));
}

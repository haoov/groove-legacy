//! The rail from the keyboard and under a carried row: a stop a session, its section's heading, the feed.

use groove_controllers::{Command, session};
use groove_types::{Section, SessionId};

use super::feed::{fed, on_feed, runs};
use super::rail_drag::{four, row};
use crate::grid::Pane;
use crate::hit::Target;
use crate::input::{Key, Modifiers};
use crate::tests::{drag_at, drawn, press, pressed};
use crate::views::rail::SessionsPane;
use crate::{Focus, Ui};

const PLAIN: Modifiers = Modifiers {
    ctrl: false,
    shift: false,
    alt: false,
};

/// The session the rail holds, by its rows' key.
pub(super) fn held(app: &groove_controllers::AppState, ui: &Ui) -> Option<u64> {
    SessionsPane::held(app, ui).map(|one| one.0)
}

/// The key of session `id`'s rows.
pub(super) fn rows_of(id: &str) -> Option<u64> {
    Some(crate::grid::key_of(SessionId::new(id)))
}

#[test]
fn j_holds_a_session_without_showing_it_and_k_reaches_its_heading_which_h_folds() {
    let mut app = four();
    app.session.selected = Some(SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    assert!(press(Key::Char('j'), PLAIN, &mut ui, &app).is_empty());
    assert_eq!(held(&app, &ui), rows_of("b"), "j steps over c's own lines");
    for _ in 0..3 {
        press(Key::Char('k'), PLAIN, &mut ui, &app);
    }
    press(Key::Char('h'), PLAIN, &mut ui, &app);
    assert!(
        ui.rail.shut.holds(Section::Active),
        "h folds the heading held"
    );
}

#[test]
fn o_shows_the_session_held_and_enter_gives_it_the_keys() {
    let mut app = four();
    app.session.selected = Some(SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    press(Key::Char('j'), PLAIN, &mut ui, &app);
    let opened = [Command::Session(session::Command::Open {
        session: SessionId::new("b"),
    })];
    assert_eq!(press(Key::Char('o'), PLAIN, &mut ui, &app), opened);
    assert_eq!(ui.focus, Focus::Rail, "o keeps the keys");
    app.session.selected = Some(SessionId::new("b"));
    assert_eq!(press(Key::Enter, PLAIN, &mut ui, &app), opened);
    assert_eq!(ui.focus, Focus::Middle, "enter gives them");
}

#[test]
fn r_on_an_explorer_held_types_session_rename_on_the_colon_line() {
    let mut app = four();
    app.session.selected = Some(SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    press(Key::Char('j'), PLAIN, &mut ui, &app);
    let sent = press(Key::Char('r'), PLAIN, &mut ui, &app);
    let shown = session::Command::Select {
        session: SessionId::new("b"),
    };
    assert_eq!(sent.first(), Some(&Command::Session(shown)));
    assert_eq!(ui.agent.command.text(), "session rename ");
}

#[test]
fn shift_j_moves_the_session_held_down_its_section() {
    let mut app = four();
    app.session.selected = Some(SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let order = app.session.in_section(Section::Active);
    let at = order.iter().position(|one| one.session.id.as_str() == "c");
    let at = at.expect("c in its section");
    let moved = press(Key::Char('J'), PLAIN, &mut ui, &app);
    let place = session::Command::Place {
        session: SessionId::new("c"),
        section: Section::Active,
        index: at + 1,
    };
    assert_eq!(moved, [Command::Session(place)]);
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
    press(Key::Char('k'), PLAIN, &mut ui, &app);
    assert_eq!(held(&app, &ui), rows_of("d"));
    press(Key::Char('j'), PLAIN, &mut ui, &app);
    assert_eq!(held(&app, &ui), rows_of("c"));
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
fn l_on_a_folded_run_of_the_feed_opens_it() {
    let app = runs();
    let mut ui = Ui {
        focus: Focus::Rail,
        ..on_feed()
    };
    press(Key::Char('j'), PLAIN, &mut ui, &app);
    press(Key::Char('l'), PLAIN, &mut ui, &app);
    let newest = groove_types::Timestamp::new(70);
    assert_eq!(ui.rail.open.map(|one| one.newest), Some(newest));
}

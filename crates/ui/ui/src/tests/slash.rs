//! `/` on a pane of the grid: the query at its foot, its hits held as typed, counted on Enter, stepped through.

use groove_controllers::{AppState, Command, session};
use groove_types::SessionId;

use super::rail_drag::four;
use crate::input::{Input, Key, Modifiers};
use crate::tests::{drawn, handle, window};
use crate::{Focus, KeyMode, Ui};

/// A key on what a fresh frame drew.
fn key(key: Key, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let hits = drawn(app, ui).1;
    let mods = Modifiers::default();
    handle(Input::Key { key, mods }, ui, app, &hits, window())
}

fn typed(text: &str, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let mut last = Vec::new();
    for one in text.chars() {
        last = key(Key::Char(one), ui, app);
    }
    last
}

fn select(id: &str) -> Vec<Command> {
    let session = SessionId::new(id);
    vec![Command::Session(session::Command::Select { session })]
}

fn on_rail() -> (AppState, Ui) {
    let mut app = four();
    app.session.selected = Some(SessionId::new("a"));
    let ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    (app, ui)
}

#[test]
fn slash_types_at_the_foot_holds_the_first_hit_and_one_esc_goes_back() {
    let (app, mut ui) = on_rail();
    key(Key::Char('/'), &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Insert, "the query has the keys");
    assert_eq!(typed("Gam", &mut ui, &app), select("c"), "held as typed");
    let (said, _) = drawn(&app, &ui);
    assert!(
        said.iter().any(|one| one == "Gam"),
        "the query row: {said:?}"
    );
    let count = ui.slash.as_ref().map(|one| one.count);
    assert_eq!(count, Some(None), "counted only on Enter");
    key(Key::Escape, &mut ui, &app);
    assert!(ui.slash.is_none(), "one esc closes it");
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
}

#[test]
fn enter_counts_the_hits_and_n_and_shift_n_step_them_around_the_ends() {
    let (app, mut ui) = on_rail();
    key(Key::Char('/'), &mut ui, &app);
    typed("lta", &mut ui, &app);
    key(Key::Enter, &mut ui, &app);
    let slash = ui.slash.as_ref().expect("the hits stay");
    assert!(!slash.typing, "the keys back on the rows");
    assert_eq!(slash.count, Some((1, 1)));
    assert_eq!(key(Key::Char('n'), &mut ui, &app), select("d"), "it wraps");
    assert_eq!(key(Key::Char('N'), &mut ui, &app), select("d"));
    key(Key::Escape, &mut ui, &app);
    assert!(ui.slash.is_none(), "esc clears the hits");
}

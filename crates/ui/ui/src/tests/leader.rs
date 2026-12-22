//! The leader: `space`, then the keys under it, which-key showing them, and RESIZE.

use groove_controllers::{AppState, Command};
use groove_gfx::Fonts;
use groove_ui_kit::base::tokens::WHICH_MS;

use super::{ALT_SHIFT, full_app, press, window};
use crate::input::{Key, Modifiers};
use crate::views::session::View;
use crate::views::session::agent_pane::Band;
use crate::{Focus, KeyMode, Ui};

fn typed(keys: &str, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let mut sent = Vec::new();
    for key in keys.chars() {
        sent = press(Key::Char(key), Modifiers::default(), ui, app);
    }
    sent
}

/// The texts drawn once which-key has waited its delay.
fn shown(ui: &Ui, app: &AppState) -> Vec<String> {
    let rested = crate::Metrics {
        tick: WHICH_MS,
        ..window()
    };
    let (frame, _) = crate::view(app, ui, rested, &mut Fonts::embedded());
    super::all_texts(&frame)
}

fn on_rail() -> Ui {
    Ui {
        focus: Focus::Rail,
        ..Ui::default()
    }
}

#[test]
fn space_runs_the_keys_under_it_as_their_chords_do() {
    let app = full_app();
    let mut ui = on_rail();
    typed(" b", &mut ui, &app);
    assert!(ui.board.open, "space b opens the board");
    let mut ui = on_rail();
    typed(" tc", &mut ui, &app);
    assert_eq!(ui.session.view, View::Diff, "space t c shows CHANGE");
    assert!(ui.prefix.is_empty());
    ui.focus = Focus::Middle;
    typed(" ee", &mut ui, &app);
    assert_eq!(ui.focus, Focus::Sidebar, "space e e: the sidebar");
    typed(" ee", &mut ui, &app);
    assert!(
        ui.session.folded && ui.focus == Focus::Middle,
        "again: hidden"
    );
    typed(" r", &mut ui, &app);
    assert_eq!(ui.focus, Focus::Rail, "space r: the rail");
}

#[test]
fn space_shows_its_groups_after_a_wait_then_a_group_s_keys_until_the_next_key() {
    let app = full_app();
    let mut ui = on_rail();
    typed(" ", &mut ui, &app);
    let (soon, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let soon = super::all_texts(&soon);
    assert!(!soon.iter().any(|said| said == "+panes"), "it waits first");
    let all = shown(&ui, &app);
    for one in ["+panes", "+find", "the board"] {
        assert!(all.iter().any(|said| said == one), "{one}: {all:?}");
    }
    typed("w", &mut ui, &app);
    let all = shown(&ui, &app);
    assert!(all.iter().any(|said| said == "split beside"), "{all:?}");
    assert!(!all.iter().any(|said| said == "the board"), "{all:?}");
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert!(!shown(&ui, &app).iter().any(|said| said == "split beside"));
}

#[test]
fn space_w_r_resizes_with_hjkl_until_esc_or_enter() {
    let app = full_app();
    let mut ui = Ui {
        focus: Focus::Middle,
        ..Ui::default()
    };
    typed(" wr", &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Resize);
    assert!(shown(&ui, &app).iter().any(|said| said == "RESIZE"));
    let moved = typed("l", &mut ui, &app);
    assert_eq!(moved.first().map(Command::id), Some("config.keep_panes"));
    assert!(
        typed("x", &mut ui, &app).is_empty(),
        "other keys do nothing"
    );
    assert_eq!(ui.key_mode(&app), KeyMode::Resize);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
}

#[test]
fn the_drawer_lands_in_normal_hears_space_and_space_a_types_on_the_agent_s_line() {
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    let mut ui = Ui::default();
    ui.settle(&app);
    ui.focus = Focus::Middle;
    press(Key::Char('j'), ALT_SHIFT, &mut ui, &app);
    assert_eq!(ui.focus, Focus::Drawer);
    assert_eq!(
        ui.key_mode(&app),
        KeyMode::Normal,
        "the drawer lands in NORMAL"
    );
    typed(" b", &mut ui, &app);
    assert!(ui.board.open, "space leads on the drawer's line");
    typed(" b", &mut ui, &app);
    typed(" a", &mut ui, &app);
    assert_eq!(ui.input(), Some(Band::Agent));
    assert_eq!(ui.key_mode(&app), KeyMode::Insert, "space a types");
}

#[test]
fn the_drawer_s_lines_and_terminal_land_in_normal_and_colon_opens_the_command_line_from_them() {
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    app.shell.reserve(&session);
    let mut ui = Ui::default();
    ui.settle(&app);
    ui.focus = Focus::Middle;
    typed(" d", &mut ui, &app);
    assert_eq!(
        (ui.focus, ui.input()),
        (Focus::Drawer, None),
        "space d: the terminal"
    );
    assert_eq!(ui.key_mode(&app), KeyMode::Normal);
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.input(), Some(Band::Agent), "esc: the agent's line");
    assert_eq!(ui.key_mode(&app), KeyMode::Normal, "esc lands in NORMAL");
    typed(":", &mut ui, &app);
    assert_eq!(ui.input(), Some(Band::Command), ": from the agent's line");
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    typed(" ahi", &mut ui, &app);
    assert_eq!(ui.key_mode(&app), KeyMode::Insert, "space a types");
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert!(matches!(sent.as_slice(), [Command::Agent(_)]), "{sent:?}");
    assert_eq!(
        ui.key_mode(&app),
        KeyMode::Normal,
        "enter sends, then NORMAL"
    );
}

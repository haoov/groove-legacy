//! The chords that move: a region and its fold, a pane's size, a list's rows, a terminal's tabs.

use groove_controllers::{Command, session, shell, workspace};

use super::*;
use crate::Focus;
use crate::input::Modifiers;

const CTRL_ALT: Modifiers = Modifiers {
    ctrl: true,
    shift: false,
    alt: true,
};

#[test]
fn alt_f_opens_the_find_line_on_the_worktree_s_files_and_a_second_gives_the_middle_the_keys() {
    let app = full_app();
    let mut ui = Ui::default();
    let asked = press(Key::Char('f'), ALT, &mut ui, &app);
    let list = Command::Workspace(workspace::Command::ListPaths);
    assert!(asked.contains(&list), "{asked:?}");
    assert!(
        ui.prompting() && ui.agent.find.text() == "file ",
        "the `?` line on files"
    );
    press(Key::Char('f'), ALT, &mut ui, &app);
    assert_eq!(ui.focus, crate::Focus::Middle);
}

#[test]
fn alt_shift_q_closes_the_session() {
    let app = full_app();
    let mut ui = Ui::default();
    let closed = press(Key::Char('q'), ALT_SHIFT, &mut ui, &app);
    let session = app.session.selected.clone().expect("a session");
    assert_eq!(
        closed,
        [Command::Session(session::Command::Close { session })]
    );
}

#[test]
fn ctrl_alt_and_a_direction_move_the_focused_pane_s_boundary_that_way() {
    let app = full_app();
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let rail = ui.split.rail;
    let kept = press(Key::Char('l'), CTRL_ALT, &mut ui, &app);
    assert!(ui.split.rail > rail, "the rail's right edge goes right");
    let keep = groove_controllers::config::Command::KeepPanes(ui.split.panes());
    assert_eq!(kept, [Command::Config(keep)], "kept for the next run");
    press(Key::Char('h'), CTRL_ALT, &mut ui, &app);
    assert_eq!(ui.split.rail, rail, "and back left");
    (ui.focus, ui.session.view) = (Focus::Sidebar, crate::views::session::View::Diff);
    let sidebar = ui.split.sidebar;
    press(Key::Char('h'), CTRL_ALT, &mut ui, &app);
    assert!(
        ui.split.sidebar > sidebar,
        "the sidebar's left edge goes left"
    );
    ui.focus = Focus::Drawer;
    let manual = ui.split.manual;
    press(Key::Char('k'), CTRL_ALT, &mut ui, &app);
    assert!(ui.split.manual > manual, "the terminals rise");
}

#[test]
fn ctrl_j_and_ctrl_k_walk_a_list_as_the_arrows_do() {
    let app = full_app();
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    let rail = |key, mods| {
        let mut ui = Ui {
            focus: Focus::Rail,
            ..Ui::default()
        };
        press(key, mods, &mut ui, &app)
    };
    assert_eq!(
        rail(Key::Char('j'), ctrl),
        rail(Key::Down, Modifiers::default())
    );
}

#[test]
fn in_the_terminal_ctrl_w_goes_to_its_shell() {
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    let id = app.shell.reserve(&session).0;
    let mut ui = Ui {
        focus: Focus::Drawer,
        ..Ui::default()
    };
    ui.set_input(None);
    ui.switch_mode(&app, crate::KeyMode::Insert);
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    let sent = shell::Command::Send {
        session,
        id,
        bytes: vec![0x17],
    };
    assert_eq!(
        press(Key::Char('w'), ctrl, &mut ui, &app),
        [Command::Shell(sent)]
    );
}

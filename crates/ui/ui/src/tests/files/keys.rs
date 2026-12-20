//! The sidebar from the keyboard: the arrows, Enter, the folds, the lists, the box.

use groove_controllers::Command;

use super::*;
use crate::Focus;
use crate::input::Modifiers;
use crate::tests::sidebar_ui;
use crate::views::session::aside::held;

fn key(key: Key, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    press(key, Modifiers::default(), ui, app)
}

#[test]
fn the_arrows_walk_the_changed_files_and_enter_hands_over_the_keys() {
    let app = with_files(&["a.rs", "b.rs"]);
    let mut ui = sidebar_ui();
    let moved = key(Key::Down, &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("a.rs".into())));
    assert!(moved.is_empty(), "the arrows only stand on a file");
    key(Key::Down, &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("b.rs".into())));
    key(Key::Enter, &mut ui, &app);
    assert_eq!(ui.focus, Focus::Middle, "Enter hands the keys to the code");
}

#[test]
fn in_the_tree_left_and_right_fold_a_folder_and_enter_opens_a_file() {
    let (app, mut ui) = super::explorer::browsing(&["src/one.rs", "top.rs"]);
    ui.focus = Focus::Sidebar;
    key(Key::Down, &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::Dir("src".into())));
    key(Key::Right, &mut ui, &app);
    assert!(ui.session.opened.contains("src"), "opened");
    key(Key::Down, &mut ui, &app);
    assert_eq!(
        held(&app, &ui),
        Some(Target::File("src/one.rs".into())),
        "into the folder"
    );
    key(Key::Up, &mut ui, &app);
    key(Key::Left, &mut ui, &app);
    assert!(!ui.session.opened.contains("src"), "shut");
    key(Key::Down, &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("top.rs".into())));
    let opened = key(Key::Enter, &mut ui, &app);
    assert!(
        opened.iter().any(|one| one.id() == "workspace.open_file"),
        "{opened:?}"
    );
}

#[test]
fn j_walks_the_worktree_l_opens_the_folder_and_h_goes_up_then_shuts_it() {
    let (app, mut ui) = super::explorer::browsing(&["src/one.rs", "top.rs"]);
    ui.focus = Focus::Sidebar;
    key(Key::Char('j'), &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::Dir("src".into())));
    key(Key::Char('l'), &mut ui, &app);
    assert!(ui.session.opened.contains("src"), "l opens it");
    key(Key::Char('j'), &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("src/one.rs".into())));
    key(Key::Char('h'), &mut ui, &app);
    assert_eq!(
        held(&app, &ui),
        Some(Target::Dir("src".into())),
        "h goes up"
    );
    assert!(ui.session.opened.contains("src"));
    key(Key::Char('h'), &mut ui, &app);
    assert!(!ui.session.opened.contains("src"), "h shuts it");
    key(Key::Char('j'), &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("top.rs".into())));
    assert_eq!(ui.focus, Focus::Sidebar, "the keys stay");
}

#[test]
fn the_file_held_stays_held_when_files_arrive_above_it() {
    let app = with_files(&["b.rs", "c.rs"]);
    let mut ui = sidebar_ui();
    key(Key::Char('j'), &mut ui, &app);
    key(Key::Char('j'), &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("c.rs".into())));
    let app = with_files(&["a.rs", "b.rs", "c.rs"]);
    assert_eq!(held(&app, &ui), Some(Target::File("c.rs".into())));
    key(Key::Char('k'), &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("b.rs".into())));
}

#[test]
fn ctrl_tab_walks_the_open_files_and_ctrl_w_closes_the_active_one() {
    let mut app = crate::tests::app();
    crate::tests::shows(&mut app, "a.rs", "a\n", "a\nb\n");
    crate::tests::shows(&mut app, "b.rs", "c\n", "c\nd\n");
    let mut ui = Ui::default();
    (ui.session.view, ui.focus) = (View::Files, Focus::Middle);
    let ctrl = Modifiers {
        ctrl: true,
        ..Modifiers::default()
    };
    let next = press(Key::Tab, ctrl, &mut ui, &app);
    assert!(
        next.iter().any(|one| one.id() == "workspace.open_file"),
        "{next:?}"
    );
    let closed = press(Key::Char('w'), ctrl, &mut ui, &app);
    assert!(
        closed.iter().any(|one| one.id() == "workspace.close_file"),
        "{closed:?}"
    );
}

#[test]
fn o_opens_the_file_held_and_the_sidebar_keeps_the_keys() {
    let app = with_files(&["a.rs", "b.rs"]);
    let mut ui = sidebar_ui();
    key(Key::Down, &mut ui, &app);
    let entered = key(Key::Enter, &mut ui.clone(), &app);
    let opened = key(Key::Char('o'), &mut ui, &app);
    assert!(!opened.is_empty() && opened == entered, "{opened:?}");
    assert_eq!(ui.focus, Focus::Sidebar);
    key(Key::Down, &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("b.rs".into())));
}

#[test]
fn shift_y_copies_the_held_file_s_absolute_path_and_t_lists_the_change_as_a_tree() {
    let app = with_files(&["a.rs", "b.rs"]);
    let mut ui = sidebar_ui();
    key(Key::Down, &mut ui, &app);
    let root = app.session.selected_worktree().map(|one| one.path.clone());
    let text = format!("{}/a.rs", root.expect("a worktree"));
    let copied = groove_controllers::workspace::Command::CopyText { text };
    assert_eq!(
        key(Key::Char('Y'), &mut ui, &app),
        [Command::Workspace(copied)]
    );
    let flat = ui.session.flat;
    key(Key::Char('t'), &mut ui, &app);
    assert_eq!(ui.session.flat, !flat);
}

#[test]
fn r_names_the_held_file_again_in_the_tree() {
    let (app, mut ui) = super::explorer::browsing(&["src/one.rs", "top.rs"]);
    ui.focus = Focus::Sidebar;
    key(Key::Char('G'), &mut ui, &app);
    assert_eq!(held(&app, &ui), Some(Target::File("top.rs".into())));
    key(Key::Char('r'), &mut ui, &app);
    let naming = ui.session.naming.as_ref().expect("the name field");
    assert_eq!(naming.field.text(), "top.rs");
}

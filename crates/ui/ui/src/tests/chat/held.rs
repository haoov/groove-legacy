//! NORMAL in the conversation: `j` `k` hold a row of the grid, `{` `}` jump turns, and the held row folds,
//! opens, copies or runs.

use groove_controllers::{AppState, Command};
use groove_gfx::Fonts;
use groove_types::chat::{Heard, Outcome};

use super::{WORKTREE, chat_ui, ran, talking};
use crate::grid::{Blocks, Pane};
use crate::hit::Hits;
use crate::input::{Input, Key, Modifiers, handle};
use crate::tests::{all_texts, changed_files, window};
use crate::views::session::View;
use crate::views::session::agent_pane::chat::ChatPane;
use crate::{Region, Ui};

/// A key in the conversation, against what the last frame drew.
fn key(c: char, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    keyed(Key::Char(c), ui, app, &hits)
}

fn keyed(key: Key, ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    let mods = Modifiers::default();
    handle(Input::Key { key, mods }, ui, app, hits, window())
}

fn turns() -> AppState {
    talking(vec![
        Heard::You("one".into()),
        Heard::Said("two".into()),
        Heard::Said("three".into()),
        Heard::You("four".into()),
        Heard::Said("five".into()),
    ])
}

#[test]
fn the_conversation_has_its_own_keys() {
    let app = turns();
    let ui = chat_ui();
    assert_eq!(ui.region(&app), Region::Chat);
    let keys = [("", '{'), ("", '}'), ("z", 'a'), ("", 'y'), ("", ',')];
    for (prefix, key) in keys {
        let heard = crate::keymap::normal(Region::Chat, (prefix, Key::Char(key)), false);
        assert!(heard.is_some(), "{prefix}{key}");
    }
    let enter = crate::keymap::normal(Region::Chat, ("", Key::Enter), false);
    assert!(enter.is_some());
    assert!(
        crate::keymap::action(Region::Chat, 'r').is_some(),
        "r in its menu"
    );
}

/// What `y` copies of the line held.
fn yanked(ui: &mut Ui, app: &AppState) -> String {
    match &key('y', ui, app)[..] {
        [Command::Workspace(groove_controllers::workspace::Command::CopyText { text })] => {
            text.clone()
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn j_and_k_walk_the_lines_g_goes_to_the_first_and_y_copies_one() {
    let app = turns();
    let mut ui = chat_ui();
    key('k', &mut ui, &app);
    assert_eq!(yanked(&mut ui, &app), "five", "k first holds the last line");
    key('k', &mut ui, &app);
    assert!(
        yanked(&mut ui, &app).starts_with("agent"),
        "a rule is a line"
    );
    key('k', &mut ui, &app);
    assert_eq!(
        yanked(&mut ui, &app),
        "",
        "the row between two blocks is blank"
    );
    key('k', &mut ui, &app);
    assert_eq!(yanked(&mut ui, &app), "four");
    key('j', &mut ui, &app);
    key('j', &mut ui, &app);
    assert!(yanked(&mut ui, &app).starts_with("agent"));
    key('g', &mut ui, &app);
    assert!(yanked(&mut ui, &app).starts_with("you"));
}

#[test]
fn braces_jump_to_where_a_turn_starts() {
    let app = turns();
    let mut ui = chat_ui();
    key('k', &mut ui, &app);
    let mut seen = Vec::new();
    for c in ['{', '{', '{', '{', '}', '}'] {
        key(c, &mut ui, &app);
        seen.push(ui.agent.place.held);
    }
    let at = 100;
    let grid = ChatPane::grid(&app, &ui, at).expect("a grid");
    let starts = [4, 3, 1, 0, 1, 3].map(|at| Some((grid.blocks.key(at), 0, 0)));
    assert_eq!(seen, starts);
}

#[test]
fn za_opens_the_steps_held_and_enter_opens_an_edit_s_hunk() {
    let path = format!("{WORKTREE}/src/lib.rs");
    let printed = Heard::Result {
        id: "cargo test".into(),
        outcome: Outcome {
            output: Some("test result: ok".into()),
            ..Outcome::default()
        },
    };
    let mut heard = vec![ran("cargo test"), printed];
    heard.extend(super::edit(&path, 3));
    let mut app = talking(heard);
    let before: String = (1..=9).map(|n| format!("line {n}\n")).collect();
    changed_files(
        &mut app,
        &[("src/lib.rs", &before, &before.replace("3\n", "three\n"))],
    );
    let mut ui = chat_ui();
    key('g', &mut ui, &app);
    key('j', &mut ui, &app);
    key('z', &mut ui, &app);
    key('a', &mut ui, &app);
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(all_texts(&frame).iter().any(|one| one == "test result: ok"));
    key('G', &mut ui, &app);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    keyed(Key::Enter, &mut ui, &app, &hits);
    assert_eq!(ui.session.view, View::Diff);
}

#[test]
fn j_and_k_walk_through_an_entry_taller_than_the_pane() {
    let long: String = (0..120).map(|n| format!("paragraph {n}\n\n")).collect();
    let app = talking(vec![Heard::Said(long), Heard::Said("after".into())]);
    let mut ui = chat_ui();
    key('k', &mut ui, &app);
    assert_eq!(yanked(&mut ui, &app), "after");
    for _ in 0..80 {
        key('k', &mut ui, &app);
    }
    assert!(
        ui.agent.place.scroll > 0.0,
        "the column follows the line held"
    );
    let held = yanked(&mut ui, &app);
    assert!(held.starts_with("paragraph"), "{held}");
    key('G', &mut ui, &app);
    assert_eq!(ui.agent.place.scroll, 0.0);
}

#[test]
fn r_runs_the_proposed_command_held() {
    let app = talking(vec![Heard::Proposed {
        id: "p1".into(),
        line: "ls".into(),
        reason: None,
    }]);
    let mut ui = chat_ui();
    key('k', &mut ui, &app);
    key(',', &mut ui, &app);
    let sent = key('r', &mut ui, &app);
    assert!(
        matches!(&sent[..], [Command::Shell(groove_controllers::shell::Command::Type { text, .. })] if text == ">> ls\r"),
        "{sent:?}"
    );
}

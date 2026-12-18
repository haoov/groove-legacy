//! The drawer's terminal as a pane of the grid: NORMAL walks its lines, INSERT types at it.
#![allow(clippy::print_stdout)]

use groove_controllers::shell_service::{Hooks, PtySpec, Terminal};
use groove_controllers::{AppState, Command, shell, workspace};

use super::*;
use crate::Focus;

/// A terminal running `script` on 80 by 24 cells, once `ready` holds.
fn spawned(script: &str, ready: impl Fn(&Terminal) -> bool) -> Terminal {
    let spec = PtySpec {
        program: "sh".into(),
        args: vec!["-c".into(), script.into()],
        cwd: "/".into(),
        env: Vec::new(),
        rows: 24,
        cols: 80,
    };
    let hooks = Hooks {
        on_damage: Box::new(|| {}),
        on_exit: Box::new(|_| {}),
    };
    let runtime = groove_controllers::SyncSpawner::new().expect("a runtime");
    let palette = groove_types::AnsiPalette::MOCHA;
    let terminal = runtime
        .block_on(Terminal::spawn(spec, palette, hooks))
        .expect("a terminal");
    for _ in 0..250 {
        if ready(&terminal) {
            return terminal;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("the terminal never got ready");
}

/// The session with `terminal` as its shell, the drawer holding the keys.
fn shelled(terminal: Terminal) -> (AppState, Ui, groove_types::SessionId, u64) {
    let mut app = full_app();
    let session = app.session.selected.clone().expect("a session");
    let id = app.shell.reserve(&session).0;
    app.shell.started(&session, id, Ok(terminal));
    let mut ui = Ui {
        focus: Focus::Drawer,
        ..Ui::default()
    };
    ui.set_input(None);
    (app, ui, session, id)
}

fn key(key: Key, mods: Modifiers, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let hits = drawn_hits(app, ui);
    handle(Input::Key { key, mods }, ui, app, &hits, window())
}

fn copied(text: &str) -> Vec<Command> {
    let text = text.to_string();
    vec![Command::Workspace(workspace::Command::CopyText { text })]
}

#[test]
fn normal_walks_the_lines_kept_above_the_screen_and_y_copies_one() {
    let terminal = spawned("seq 1 60; sleep 30", |one| one.shape().above > 0);
    let (app, mut ui, ..) = shelled(terminal);
    key(Key::Escape, ALT, &mut ui, &app);
    assert_eq!(ui.key_mode(&app), crate::KeyMode::Normal);
    let none = Modifiers::default();
    key(Key::Char('g'), none, &mut ui, &app);
    assert_eq!(key(Key::Char('y'), none, &mut ui, &app), copied("1"));
    key(Key::Char('j'), none, &mut ui, &app);
    assert_eq!(key(Key::Char('y'), none, &mut ui, &app), copied("2"));
    assert!(
        ui.session.grids.place.scroll > 0.0,
        "the column scrolled back"
    );
}

#[test]
fn insert_types_at_the_terminal_again_after_normal() {
    let terminal = spawned("printf ready; sleep 30", |one| one.shape().used > 0);
    let (app, mut ui, session, id) = shelled(terminal);
    key(Key::Escape, ALT, &mut ui, &app);
    key(Key::Char('i'), Modifiers::default(), &mut ui, &app);
    let typed = key(Key::Char('a'), Modifiers::default(), &mut ui, &app);
    let send = shell::Command::Send {
        session,
        id,
        bytes: b"a".to_vec(),
    };
    assert_eq!(typed, [Command::Shell(send)]);
}

#[test]
#[ignore]
fn time_a_full_screen_of_coloured_output() {
    let script = "for i in $(seq 1 24); do for c in $(seq 1 8); do \
        printf '\\033[3%dm#########\\033[0m ' $((c % 8)); done; echo; done; sleep 30";
    let terminal = spawned(script, |one| one.shape().len() >= 24);
    let (app, ui, ..) = shelled(terminal);
    let mut fonts = groove_gfx::Fonts::embedded();
    let _ = crate::view(&app, &ui, window(), &mut fonts);
    let runs = 50;
    let started = std::time::Instant::now();
    for _ in 0..runs {
        let _ = crate::view(&app, &ui, window(), &mut fonts);
    }
    println!(
        "a frame over a full coloured terminal: {:?}",
        started.elapsed() / runs
    );
    let started = std::time::Instant::now();
    for _ in 0..runs {
        let _ = crate::view(&app, &ui.clone(), window(), &mut fonts);
    }
    println!("its rows laid again: {:?}", started.elapsed() / runs);
}

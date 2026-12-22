//! The drawer's terminal as a pane of the grid: NORMAL walks its lines, INSERT types at it.
#![allow(clippy::print_stdout)]

use groove_controllers::shell_service::{Hooks, PtySpec, Terminal};
use groove_controllers::{AppState, Command, shell, workspace};

use super::*;
use crate::Focus;

/// A terminal running `script` on 80 by 24 cells, once `ready` holds.
fn spawned(script: &str, ready: impl Fn(&Terminal) -> bool) -> Terminal {
    sized(script, (80, 24), ready)
}

/// A terminal running `script` on `cols` by `rows` cells, once `ready` holds.
fn sized(script: &str, (cols, rows): (u16, u16), ready: impl Fn(&Terminal) -> bool) -> Terminal {
    let spec = PtySpec {
        program: "sh".into(),
        args: vec!["-c".into(), script.into()],
        cwd: "/".into(),
        env: Vec::new(),
        rows,
        cols,
    };
    let hooks = Hooks {
        on_damage: Box::new(|| {}),
        on_exit: Box::new(|_| {}),
    };
    let runtime = groove_controllers::SyncSpawner::new().expect("a runtime");
    let palette = groove_types::AnsiPalette::DEFENSE;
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
fn the_row_held_in_normal_stays_on_its_line_as_the_scrollback_sheds_its_head() {
    let script = "seq 1 10030; read x; seq 10031 10090; sleep 30";
    let terminal = spawned(script, |one| one.shape().shed > 0);
    let (app, mut ui, session, _) = shelled(terminal);
    let none = Modifiers::default();
    key(Key::Escape, ALT, &mut ui, &app);
    for one in ['G', 'k', 'k', '0', 'e'] {
        key(Key::Char(one), none, &mut ui, &app);
    }
    assert_eq!(key(Key::Char('y'), none, &mut ui, &app), copied("10029"));
    let shell = app.shell.shell(&session).expect("the shell");
    let terminal = shell.terminal.as_ref().expect("the terminal");
    let shed = terminal.shape().shed;
    terminal.write(b"\n").expect("written");
    for _ in 0..250 {
        if terminal.shape().shed >= shed + 60 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(terminal.shape().shed >= shed + 60, "the head was shed");
    assert_eq!(key(Key::Char('y'), none, &mut ui, &app), copied("10029"));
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
    for (cols, rows, window) in [(80, 24, window()), (200, 60, metrics(2400, 1600, 1.0))] {
        let script = format!(
            "for i in $(seq 1 {rows}); do for c in $(seq 1 {runs}); do \
            printf '\\033[3%dm#########\\033[0m ' $((c % 8)); done; echo; done; sleep 30",
            runs = cols / 10
        );
        let ready = |one: &Terminal| one.shape().len() >= usize::from(rows);
        let (app, ui, ..) = shelled(sized(&script, (cols, rows), ready));
        let mut fonts = groove_gfx::Fonts::embedded();
        let _ = crate::view(&app, &ui, window, &mut fonts);
        let runs = 50;
        let started = std::time::Instant::now();
        for _ in 0..runs {
            let _ = crate::view(&app, &ui, window, &mut fonts);
        }
        let still = started.elapsed() / runs;
        let started = std::time::Instant::now();
        for _ in 0..runs {
            let _ = crate::view(&app, &ui.clone(), window, &mut fonts);
        }
        let laid = started.elapsed() / runs;
        println!("{cols}x{rows} coloured: {still:?} a frame, {laid:?} its rows laid again");
    }
}

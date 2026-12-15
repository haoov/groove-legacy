//! The command line: alt+a puts the agent's line at its foot, alt+t gives the keys back to the
//! shell, and a short screen stands against the foot with the pointer on the same cells.

use groove_controllers::shell_service::{Hooks, PtySpec, Terminal};
use groove_controllers::{AppState, Command, shell};

use super::*;
use crate::Focus;
use crate::hit::Target;

fn session(app: &AppState) -> groove_types::SessionId {
    app.session.selected.clone().expect("a session is open")
}

#[test]
fn alt_a_opens_the_command_line_on_the_agent_s_line_and_a_terminal_when_none() {
    let app = full_app();
    let mut ui = Ui::default();
    let asked = press(Key::Char('a'), ALT, &mut ui, &app);
    assert!(ui.on_line(), "the line has the keys");
    let open = shell::Command::Open {
        session: session(&app),
        cols: 80,
        rows: 24,
    };
    assert_eq!(asked, [Command::Shell(open)]);
    let hits = drawn_hits(&app, &ui);
    assert!(hits.rect_of(&Target::Prompt).is_some(), "the line is drawn");
}

#[test]
fn alt_a_over_a_terminal_opens_none_and_alt_t_gives_the_terminal_the_keys() {
    let mut app = full_app();
    app.shell.reserve(&session(&app), false);
    let mut ui = Ui::default();
    assert!(press(Key::Char('a'), ALT, &mut ui, &app).is_empty());
    assert!(ui.on_line());
    assert!(press(Key::Escape, Modifiers::default(), &mut ui, &app).is_empty());
    assert!(ui.on_line(), "escape keeps the line");
    press(Key::Char('t'), ALT, &mut ui, &app);
    assert!(ui.on_terminal());
    assert_eq!(ui.focus, Focus::Drawer);
}

#[test]
fn a_short_screen_fits_the_command_line_to_its_rows_and_the_pointer_finds_its_first_row() {
    let mut app = full_app();
    let id = app.shell.reserve(&session(&app), false);
    app.shell.started(&session(&app), id, Ok(printed()));
    let mut ui = Ui::default();
    ui.settle(&app);
    let hits = drawn_hits(&app, &ui);
    let pane = hits.rect_of(&Target::Shell(id)).expect("its pane");
    let tokens = window().tokens();
    let whole = crate::layout::Layout::full(window(), &ui).shell_panes(&tokens, (1, false))[0];
    assert!(pane.h < whole.h, "{pane:?} shorter than {whole:?}");
    let ((x, y), _) = hits.grid(id).expect("its grid's origin");
    let asked = pressed(x + 1.0, y + 1.0, &mut ui, &app, &hits);
    let rows: Vec<usize> = asked
        .iter()
        .filter_map(|one| match one {
            Command::Shell(shell::Command::Select { row, col, .. }) => Some(row + col),
            _ => None,
        })
        .collect();
    assert_eq!(rows, [0], "the first cell of the first row");
}

/// A terminal that printed one line and waits.
fn printed() -> Terminal {
    let spec = PtySpec {
        program: "sh".into(),
        args: vec!["-c".into(), "printf 'hello'; sleep 30".into()],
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
    for _ in 0..100 {
        if terminal.screen().line(0) == "hello" {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert_eq!(terminal.screen().line(0), "hello");
    terminal
}

#[test]
fn entering_a_session_opens_a_terminal_once_when_it_holds_none() {
    let mut app = full_app();
    let mut ui = Ui::default();
    ui.settle(&app);
    let (cols, rows) = groove_controllers::session::FIRST_SIZE;
    let open = shell::Command::Open {
        session: session(&app),
        cols,
        rows,
    };
    assert_eq!(
        crate::input::shelled(&mut ui, &app),
        Some(Command::Shell(open))
    );
    assert_eq!(crate::input::shelled(&mut ui, &app), None, "once a visit");
    app.shell.reserve(&session(&app), false);
    let mut ui = Ui::default();
    ui.settle(&app);
    assert_eq!(crate::input::shelled(&mut ui, &app), None, "one is there");
}

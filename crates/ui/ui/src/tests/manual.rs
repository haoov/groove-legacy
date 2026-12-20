//! The drawer's terminal: the chord opens it, a click gives it the keyboard.

use groove_controllers::{AppState, Command, shell};

use super::*;
use crate::Focus;
use crate::hit::Target;

fn session(app: &AppState) -> groove_types::SessionId {
    app.session.selected.clone().expect("a session is open")
}

#[test]
fn the_terminals_chord_opens_a_terminal_only_when_none_runs() {
    let mut app = full_app();
    let mut ui = Ui::default();
    let asked = press(Key::Char('\''), crate::tests::ALT, &mut ui, &app);
    let (cols, rows) = groove_controllers::session::FIRST_SIZE;
    let open = shell::Command::Open {
        session: session(&app),
        cols,
        rows,
    };
    assert_eq!(asked, [Command::Shell(open)]);
    assert_eq!(ui.focus, Focus::Drawer);
    press(Key::Char('\''), crate::tests::ALT, &mut ui, &app);
    app.shell.reserve(&session(&app));
    let again = press(Key::Char('\''), crate::tests::ALT, &mut ui, &app);
    assert!(again.is_empty(), "the live one takes the keys");
}

#[test]
fn a_clicked_terminal_takes_the_keys_and_the_paste() {
    let mut app = full_app();
    let id = app.shell.reserve(&session(&app)).0;
    let mut ui = Ui::default();
    ui.set_input(None);
    let hits = drawn_hits(&app, &ui);
    let grid = hits.rect_of(&Target::Shell(id)).expect("its grid");
    click(grid, &mut ui, &app, &hits);
    assert_eq!(ui.focus, Focus::Drawer);
    press(Key::Char('i'), Modifiers::default(), &mut ui, &app);
    let typed = press(Key::Char('a'), Modifiers::default(), &mut ui, &app);
    let send = shell::Command::Send {
        session: session(&app),
        id,
        bytes: b"a".to_vec(),
    };
    assert_eq!(typed, [Command::Shell(send)]);
    let pasted = handle(Input::Paste("ls".into()), &mut ui, &app, &hits, window());
    let paste = shell::Command::Paste {
        session: session(&app),
        id,
        text: "ls".into(),
    };
    assert_eq!(pasted, [Command::Shell(paste)]);
}

#[test]
fn a_press_on_a_terminal_selects_and_letting_go_copies() {
    let mut app = full_app();
    let id = app.shell.reserve(&session(&app)).0;
    let mut ui = Ui::default();
    ui.set_input(None);
    let hits = drawn_hits(&app, &ui);
    let grid = hits.rect_of(&Target::Shell(id)).expect("its grid");
    let asked = click(grid, &mut ui, &app, &hits);
    let said: Vec<&str> = asked.iter().map(|one| one.id()).collect();
    assert_eq!(said, ["shell.select"]);
    assert_eq!(
        ui.held,
        Some(crate::Held::Selecting(crate::Grid::Shell(id)))
    );
    let (x, y) = (grid.x + grid.w / 2.0 + 40.0, grid.y + grid.h / 2.0);
    let carried = drag_at(x, y, &mut ui, &app, &hits);
    let said: Vec<&str> = carried.iter().map(|one| one.id()).collect();
    assert_eq!(
        said,
        ["shell.select"],
        "it carries while the button is down"
    );
    let let_go = handle(Input::Release, &mut ui, &app, &hits, window());
    let copy = shell::Command::Copy {
        session: session(&app),
        id,
    };
    assert_eq!(let_go, [Command::Shell(copy)]);
}

#[test]
fn the_copy_chord_on_a_terminal_copies_that_terminal() {
    let mut app = full_app();
    let id = app.shell.reserve(&session(&app)).0;
    let mut ui = Ui {
        focus: Focus::Drawer,
        ..Ui::default()
    };
    ui.set_input(None);
    let copied = press(Key::Char('c'), CTRL_SHIFT, &mut ui, &app);
    let copy = shell::Command::Copy {
        session: session(&app),
        id,
    };
    assert_eq!(copied, [Command::Shell(copy)]);
}

#[test]
fn a_program_that_reads_the_mouse_hears_it_and_shift_selects_instead() {
    let mut app = full_app();
    let id = app.shell.reserve(&session(&app)).0;
    let reader = mouse_reader();
    app.shell.started(&session(&app), id, Ok(reader));
    let mut ui = Ui::default();
    ui.set_input(None);
    let hits = drawn_hits(&app, &ui);
    let grid = hits.rect_of(&Target::Shell(id)).expect("its grid");
    let (x, y) = (grid.x + grid.w / 2.0, grid.y + grid.h / 2.0);
    let act = |input: Input, ui: &mut Ui| -> Vec<&'static str> {
        let out = handle(input, ui, &app, &hits, window());
        out.iter().map(|one| one.id()).collect()
    };
    let press = |shift| Input::Press {
        x,
        y,
        mods: Modifiers {
            shift,
            ..Modifiers::default()
        },
    };
    assert_eq!(act(press(false), &mut ui), ["shell.click"]);
    let moved = Input::Move { x: x + 40.0, y };
    assert_eq!(act(moved.clone(), &mut ui), ["shell.drag"]);
    assert_eq!(act(Input::Release, &mut ui), ["shell.click"]);
    assert_eq!(act(press(true), &mut ui), ["shell.select"]);
    assert_eq!(
        act(moved, &mut ui),
        ["shell.select"],
        "shift drags a selection"
    );
    assert_eq!(act(Input::Release, &mut ui), ["shell.copy"]);
}

/// A terminal whose program has asked for the mouse.
fn mouse_reader() -> groove_controllers::shell_service::Terminal {
    use groove_controllers::shell_service::{Hooks, PtySpec, Terminal};
    let spec = PtySpec {
        program: "sh".into(),
        args: vec![
            "-c".into(),
            "printf '\\033[?1000h\\033[?1006h'; sleep 30".into(),
        ],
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
    let terminal = runtime
        .block_on(Terminal::spawn(
            spec,
            groove_types::AnsiPalette::DEFENSE,
            hooks,
        ))
        .expect("a terminal");
    for _ in 0..100 {
        if terminal.reads_mouse() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    assert!(terminal.reads_mouse(), "the program asked for the mouse");
    terminal
}

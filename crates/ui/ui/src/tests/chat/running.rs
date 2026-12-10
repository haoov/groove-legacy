//! A command running in Groove's bash: its block is a terminal that takes the keys once clicked.

use std::time::{Duration, Instant};

use groove_controllers::shell_service::{AnsiPalette, Hooks, PtySpec, Rc, Terminal, bash, spawn};
use groove_controllers::{AppState, Command, shell};
use groove_gfx::Fonts;
use groove_types::SessionId;

use super::{prompt_ui, talking};
use crate::hit::Target;
use crate::input::{Key, Modifiers};
use crate::tests::{click, press, typed, window};

/// Session `a`'s bash, `sleep 5` running in it.
fn sleeping(app: &mut AppState, home: &std::path::Path) -> u64 {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let own = home.join("shell.bash");
    let rc = Rc {
        bashrc: false,
        own: &own,
    };
    let (program, args) = runtime.block_on(bash(home, rc)).unwrap();
    let env = vec![("HOME".into(), home.display().to_string())];
    let (cols, rows, cwd) = (60, 16, home.into());
    let spec = PtySpec {
        program,
        args,
        cwd,
        env,
        rows,
        cols,
    };
    let hooks = Hooks {
        on_damage: Box::new(|| {}),
        on_exit: Box::new(|_| {}),
    };
    let palette = AnsiPalette::MOCHA;
    let terminal: Terminal = runtime.block_on(spawn(spec, palette, hooks)).unwrap();
    let session = SessionId::new("a");
    let (id, _) = app.shell.bind(&session);
    app.shell.started(&session, id, Ok(terminal));
    app.shell.run(&session, "sleep 5");
    let deadline = Instant::now() + Duration::from_secs(10);
    let running = |app: &AppState| {
        let terminal = app
            .shell
            .bound(&session)
            .and_then(|one| one.shell.terminal.as_ref());
        terminal.is_some_and(|one| one.running())
    };
    while !running(app) {
        assert!(Instant::now() < deadline, "the command never ran");
        std::thread::sleep(Duration::from_millis(20));
    }
    id
}

#[test]
fn while_a_command_runs_the_prompt_takes_no_line_and_its_block_takes_the_keys_once_clicked() {
    let home = tempfile::tempdir().unwrap();
    let mut app = talking(Vec::new());
    let id = sleeping(&mut app, home.path());
    let mut ui = prompt_ui();
    typed("$", &mut ui, &app);
    assert!(typed("ls", &mut ui, &app).is_empty());
    assert!(press(Key::Enter, Modifiers::default(), &mut ui, &app).is_empty());
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let block = hits
        .rect_of(&Target::Running)
        .expect("the running block is drawn");
    click(block, &mut ui, &app, &hits);
    let sent = typed("y", &mut ui, &app);
    let send = shell::Command::Send {
        session: SessionId::new("a"),
        id,
        bytes: b"y".to_vec(),
    };
    assert_eq!(sent, vec![Command::Shell(send)]);
    let terminal = app.shell.bound(&SessionId::new("a")).unwrap();
    let _ = terminal.shell.terminal.as_ref().unwrap().terminate();
}

use std::path::Path;
use std::time::Duration;

use super::screen::{run, wait};
use crate::{Hooks, PtySpec, Rc, Terminal};

#[test]
fn a_tagged_command_is_sent_once_with_its_line_output_and_exit_code() {
    let script = r"printf '\033]7;file://box/srv\007\033]633;P;Branch=main\007\033]133;A\007$ \033]133;B\007ls -a\r\n\033]633;GrooveSend\007\033]133;C\007one\r\ntwo\r\n\033]133;D;3\007'";
    let (term, rx) = run(script, 40, 10);
    wait(&rx);
    let sent = term.take_sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].line, "ls -a");
    assert_eq!(&*sent[0].output, "one\ntwo");
    assert_eq!((sent[0].exit, sent[0].lines), (Some(3), 2));
    assert!(term.take_sent().is_empty(), "taken once");
    let told = term.told();
    assert_eq!(
        (told.cwd.as_deref(), told.branch.as_deref()),
        (Some("/srv"), Some("main"))
    );
    assert_eq!(
        told.last.map(|(exit, _)| exit),
        Some(Some(3)),
        "the last run's exit"
    );
    assert_eq!(term.runs(), 1, "the runs that ended, counted");
    assert!(!term.running());
}

#[test]
fn a_command_not_tagged_is_never_sent() {
    let script =
        r"printf '\033]133;A\007$ \033]133;B\007ls\r\n\033]133;C\007one\r\n\033]133;D;0\007'";
    let (term, rx) = run(script, 40, 10);
    wait(&rx);
    assert!(term.take_sent().is_empty());
}

#[test]
fn the_prompt_row_is_known_while_the_shell_waits_and_not_while_a_command_runs() {
    let script = r"printf 'a\r\nb\r\n\033]133;A\007$ \033]133;B\007'; sleep 0.3";
    let (term, rx) = run(script, 40, 10);
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(term.prompt_from(), Some(2));
    wait(&rx);
    let script = r"printf '\033]133;A\007$ \033]133;B\007x\r\n\033]133;C\007'; sleep 0.3";
    let (term, rx) = run(script, 40, 10);
    std::thread::sleep(Duration::from_millis(150));
    assert_eq!(term.prompt_from(), None);
    assert!(term.running());
    wait(&rx);
}

/// Groove's bash on a scratch home, so no user file is read.
fn groove_bash(home: &Path) -> Terminal {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let rc = Rc {
        bashrc: false,
        own: &home.join("shell.bash"),
    };
    let (program, args) = runtime.block_on(crate::bash(home, rc)).unwrap();
    let spec = PtySpec {
        program,
        args,
        cwd: home.into(),
        env: vec![
            ("HOME".into(), home.display().to_string()),
            ("KUBECONFIG".into(), "/k/one".into()),
        ],
        rows: 20,
        cols: 60,
    };
    let hooks = Hooks {
        on_damage: Box::new(|| {}),
        on_exit: Box::new(|_| {}),
    };
    runtime
        .block_on(Terminal::spawn(spec, crate::tests::screen::P, hooks))
        .unwrap()
}

/// Until a sent command has ended.
#[track_caller]
fn sent(term: &Terminal) -> crate::Run {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        if let Some(one) = term.take_sent().pop() {
            return one;
        }
        assert!(std::time::Instant::now() < deadline, "nothing was sent");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn groove_s_bash_sends_a_line_typed_after_two_chevrons_and_runs_it_without_them() {
    let home = tempfile::tempdir().unwrap();
    let own = "alias hi='echo hello'\nPROMPT_COMMAND='PS1=\"x\\$ \"'\n";
    std::fs::write(home.path().join("shell.bash"), own).unwrap();
    let term = groove_bash(home.path());
    term.write(b"echo quiet\r").unwrap();
    term.write(b">>  hi\r").unwrap();
    let one = sent(&term);
    assert_eq!(
        (one.line.as_str(), &*one.output, one.exit),
        ("hi", "hello", Some(0))
    );
    term.write(b">> false\r").unwrap();
    assert_eq!(sent(&term).exit, Some(1));
    term.write(b"cd /\r").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert!(term.take_sent().is_empty(), "a plain line is not sent");
    assert_eq!(term.told().cwd.as_deref(), Some("/"));
    assert_eq!(term.kubeconfig().as_deref(), Some("/k/one"));
    let _ = term.terminate();
}

#[test]
fn a_long_sent_output_keeps_its_last_lines() {
    let home = tempfile::tempdir().unwrap();
    let term = groove_bash(home.path());
    term.write(b">>seq 1 12000\r").unwrap();
    let one = sent(&term);
    assert_eq!(one.lines, 12000);
    assert_eq!(one.output.lines().count(), crate::KEPT);
    assert_eq!(one.output.lines().last(), Some("12000"));
    let _ = term.terminate();
}

use std::path::Path;
use std::time::Duration;

use super::screen::{run, wait};
use crate::{Hooks, PtySpec, Rc, Terminal};

#[test]
fn a_marked_command_keeps_its_line_its_output_and_its_exit_code() {
    let script = r"printf '\033]7;file://box/srv\007\033]133;A\007$ \033]133;B\007ls -a\r\n\033]133;C\007one\r\ntwo\r\n\033]133;D;3\007'";
    let (term, rx) = run(script, 40, 10);
    wait(&rx);
    let runs = term.runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].line, "ls -a");
    assert_eq!(&*runs[0].output, "one\ntwo");
    assert_eq!(runs[0].exit, Some(3));
    assert_eq!(runs[0].cwd.as_deref(), Some("/srv"));
    assert!(!term.running());
}

#[test]
fn a_command_still_running_has_no_exit_yet() {
    let script = r"printf '\033]133;B\007sleep\r\n\033]133;C\007'; sleep 0.3";
    let (term, rx) = run(script, 40, 5);
    std::thread::sleep(Duration::from_millis(150));
    assert!(term.running());
    assert_eq!(term.runs()[0].exit, None);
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

/// Until `count` commands have ended.
#[track_caller]
fn ended(term: &Terminal, count: usize) -> Vec<crate::Run> {
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        let runs = term.runs();
        if runs.iter().filter(|one| one.exit.is_some()).count() >= count {
            return runs;
        }
        assert!(std::time::Instant::now() < deadline, "{runs:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn groove_s_bash_marks_each_command_past_a_prompt_rewritten_each_time() {
    let home = tempfile::tempdir().unwrap();
    let own = "alias hi='echo hello'\nPROMPT_COMMAND='PS1=\"x\\$ \"'\n";
    std::fs::write(home.path().join("shell.bash"), own).unwrap();
    let term = groove_bash(home.path());
    term.write(b"hi\r").unwrap();
    ended(&term, 1);
    term.write(b"false\r").unwrap();
    ended(&term, 2);
    term.write(b"cd /\r").unwrap();
    let runs = ended(&term, 3);
    let seen: Vec<(&str, &str, Option<i32>)> = runs
        .iter()
        .map(|one| (one.line.as_str(), &*one.output, one.exit))
        .collect();
    assert_eq!(
        seen,
        [
            ("hi", "hello", Some(0)),
            ("false", "", Some(1)),
            ("cd /", "", Some(0))
        ]
    );
    term.write(b"\r").unwrap();
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(
        term.runs().len(),
        3,
        "an empty line runs nothing: {:?}",
        term.runs()
    );
    assert_eq!(term.cwd().as_deref(), Some("/"));
    assert_eq!(term.kubeconfig().as_deref(), Some("/k/one"));
    let _ = term.terminate();
}

#[test]
fn a_long_output_keeps_its_last_lines_and_the_next_command_reads_true() {
    let home = tempfile::tempdir().unwrap();
    let term = groove_bash(home.path());
    term.write(b"seq 1 12000\r").unwrap();
    ended(&term, 1);
    term.write(b"echo after\r").unwrap();
    let runs = ended(&term, 2);
    assert_eq!(runs[0].lines, 12000);
    assert_eq!(runs[0].output.lines().count(), crate::KEPT);
    assert_eq!(runs[0].output.lines().last(), Some("12000"));
    assert_eq!(&*runs[1].output, "after");
    let _ = term.terminate();
}

#[test]
fn a_running_command_shows_from_the_row_its_output_starts_on() {
    let home = tempfile::tempdir().unwrap();
    let term = groove_bash(home.path());
    term.write(b"echo one; sleep 2\r").unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    let (screen, from) = loop {
        let shown = term
            .live()
            .filter(|(screen, from)| screen.line(*from).starts_with("one"));
        if let Some(shown) = shown {
            break shown;
        }
        assert!(std::time::Instant::now() < deadline);
        std::thread::sleep(Duration::from_millis(20));
    };
    assert!(screen.line(from.saturating_sub(1)).contains("sleep 2"));
    let _ = term.terminate();
}

//! The commands run at the prompt among the conversation: folded when quick, a block otherwise.

use std::time::Duration;

use groove_controllers::shell_service::Run;
use groove_types::Timestamp;
use groove_types::chat::Entry;

use crate::views::session::agent_pane::entry::Row;
use crate::views::session::agent_pane::ran::merged;

fn ran(line: &str, at: i64, (exit, took): (Option<i32>, u64), output: &str) -> Run {
    Run {
        line: line.into(),
        cwd: None,
        output: output.into(),
        lines: output.lines().count(),
        exit,
        started: Timestamp::new(at),
        took: exit.map(|_| Duration::from_secs(took)),
    }
}

/// Each row as a word: `you`, `fold 2`, `ran ls`.
fn read(rows: &[Row]) -> Vec<String> {
    let one = |row: &Row| match row {
        Row::Entry { .. } => "you".to_string(),
        Row::Fold(runs) => format!("fold {}", runs.len()),
        Row::Ran(run) => format!("ran {}", run.line),
        _ => "other".to_string(),
    };
    rows.iter().map(one).collect()
}

fn said(entry: &Entry, at: i64) -> Row<'_> {
    Row::Entry {
        entry,
        at: Some(Timestamp::new(at)),
        head: false,
    }
}

#[test]
fn quick_commands_fold_and_a_failed_or_long_one_stands_alone_before_what_follows() {
    let hello = Entry::You("why".into());
    let runs = [
        ran("git pull", 10, (Some(0), 1), "Already up to date."),
        ran("cd crates", 11, (Some(0), 0), ""),
        ran("cargo test", 12, (Some(101), 38), "FAILED"),
        ran("cargo build", 13, (Some(0), 60), "Finished"),
    ];
    let (rows, after) = merged(vec![said(&hello, 20)], &runs, None);
    let want = ["fold 2", "ran cargo test", "ran cargo build", "you"];
    assert_eq!(read(&rows), want);
    assert_eq!(after, 0);
}

#[test]
fn the_newest_quick_command_that_printed_stands_alone_until_something_follows() {
    let hello = Entry::You("why".into());
    let runs = [
        ran("cd crates", 10, (Some(0), 0), ""),
        ran("ls", 11, (Some(0), 0), "ui\nkit"),
    ];
    let (rows, after) = merged(vec![said(&hello, 5)], &runs, None);
    assert_eq!(read(&rows), ["you", "fold 1", "ran ls"]);
    assert_eq!(
        after, 2,
        "two rows end the conversation after the agent's last"
    );
    let (rows, _) = merged(vec![said(&hello, 20)], &runs, None);
    assert_eq!(read(&rows), ["fold 2", "you"]);
}

#[test]
fn a_command_still_running_stands_alone() {
    let runs = [ran("cargo test", 10, (None, 0), "running 4 tests")];
    let (rows, _) = merged(Vec::new(), &runs, None);
    assert_eq!(read(&rows), ["ran cargo test"]);
}

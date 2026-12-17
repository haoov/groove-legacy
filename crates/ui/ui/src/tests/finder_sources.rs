//! The `?` line's sources: named first, then what each asks, lists and opens.

use groove_controllers::{AppState, Command, workspace};
use groove_types::{CommitEntry, Timestamp};

use crate::Ui;
use crate::finder::line;
use crate::input::{Key, Modifiers};
use crate::tests::{full_app, press, typed};

const FIND: Modifiers = Modifiers {
    alt: true,
    shift: true,
    ctrl: false,
};

fn names(app: &AppState, ui: &Ui) -> Vec<String> {
    let rows = line::rows(app, &ui.recent, &ui.agent.find.text());
    rows.into_iter().map(|one| one.name).collect()
}

#[test]
fn the_find_line_lists_only_the_sources_until_one_is_named_and_tab_fills_it() {
    let app = full_app();
    let mut ui = Ui::default();
    let asked = press(Key::Char('/'), FIND, &mut ui, &app);
    assert!(ui.prompting() && asked.iter().all(|one| one.id() != "workspace.list_paths"));
    let words = [
        "file", "grep", "commit", "session", "worktree", "ns", "kind",
    ];
    assert_eq!(names(&app, &ui), words);
    typed("co", &mut ui, &app);
    assert_eq!(names(&app, &ui), ["commit"]);
    let asked = press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.agent.find.text(), "commit ");
    assert!(asked.contains(&Command::Workspace(workspace::Command::ListCommits)));
}

#[test]
fn grep_searches_every_file_lists_a_row_a_line_and_opens_one_at_its_line() {
    let mut app = full_app();
    let mut ui = Ui::default();
    press(Key::Char('/'), FIND, &mut ui, &app);
    typed("grep ", &mut ui, &app);
    let asked = press(Key::Char('x'), Modifiers::default(), &mut ui, &app);
    let search = workspace::Command::SearchText {
        needle: "x".into(),
        only: Vec::new(),
    };
    assert!(asked.contains(&Command::Workspace(search)), "{asked:?}");
    app.workspace.found = Some(("x".into(), vec![found("src/a.rs", 3), found("src/a.rs", 9)]));
    assert_eq!(names(&app, &ui), ["src/a.rs:3", "src/a.rs:9"]);
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    let opened = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let caret = groove_types::Caret::new(8, 0);
    let open = workspace::Command::OpenFile {
        path: "src/a.rs".into(),
        at: Some(groove_types::Selection::at(caret)),
    };
    assert_eq!(opened, [Command::Workspace(open)]);
}

fn found(path: &str, line: u32) -> groove_controllers::workspace_service::Found {
    groove_controllers::workspace_service::Found {
        path: path.into(),
        line,
        text: "let x = 1;".into(),
        at: 4..5,
    }
}

#[test]
fn commits_are_asked_for_ranked_by_subject_and_one_opens_in_diff() {
    let mut app = full_app();
    let mut ui = Ui::default();
    press(Key::Char('/'), FIND, &mut ui, &app);
    let asked = typed("commit ", &mut ui, &app);
    assert!(asked.contains(&Command::Workspace(workspace::Command::ListCommits)));
    let commit = |sha: &str, message: &str| CommitEntry {
        sha: sha.into(),
        short_sha: sha[..4].into(),
        message: message.into(),
        author: "alice".into(),
        at: Timestamp::new(0),
        is_base: false,
    };
    app.workspace.logged = vec![
        commit("aaaa1111", "feat: rail"),
        commit("bbbb2222", "fix: finder keys"),
    ];
    typed("finder", &mut ui, &app);
    let opened = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let open = workspace::Command::OpenCommit {
        sha: "bbbb2222".into(),
    };
    assert_eq!(opened, [Command::Workspace(open)]);
    assert_eq!(ui.session.view, crate::views::session::View::Diff);
}

#[test]
fn a_pick_comes_back_first_before_a_letter_is_typed() {
    let mut app = full_app();
    app.session
        .open
        .push(crate::tests::open("gh-o-r-7", "Gamma").into());
    let mut ui = Ui::default();
    press(Key::Char('s'), crate::tests::ALT, &mut ui, &app);
    typed("gam", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    press(Key::Char('s'), crate::tests::ALT, &mut ui, &app);
    let names = names(&app, &ui);
    assert_eq!(
        names.first().map(String::as_str),
        Some("Gamma"),
        "{names:?}"
    );
    let gammas = names.iter().filter(|one| *one == "Gamma").count();
    assert_eq!(gammas, 1, "once: {names:?}");
}

#[test]
fn ctrl_j_and_ctrl_k_walk_the_band_s_rows_as_the_arrows_do() {
    let app = full_app();
    let ctrl = Modifiers {
        ctrl: true,
        ..Default::default()
    };
    for (key, mods) in [(Key::Char('/'), FIND), (Key::Char(';'), FIND)] {
        let mut ui = Ui::default();
        press(key, mods, &mut ui, &app);
        press(Key::Char('j'), ctrl, &mut ui, &app);
        press(Key::Char('j'), ctrl, &mut ui, &app);
        assert_eq!(ui.agent.offered, 2, "{:?}", ui.agent.band);
        press(Key::Char('k'), ctrl, &mut ui, &app);
        assert_eq!(ui.agent.offered, 1, "{:?}", ui.agent.band);
    }
}

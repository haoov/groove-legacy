//! The finder's TEXT and COMMITS: what each asks, what it lists, and what a pick opens.

use groove_controllers::{Command, workspace};
use groove_types::{CommitEntry, Timestamp};

use crate::finder::Source;
use crate::input::{Key, Modifiers};
use crate::tests::{full_app, press, typed};
use crate::{Overlay, Ui};

fn finder(ui: &Ui) -> &crate::finder::Finder {
    match &ui.overlay {
        Some(Overlay::Finder(one)) => one,
        _ => panic!("the finder"),
    }
}

#[test]
fn text_searches_every_file_lists_lines_under_their_file_and_opens_one_at_its_line() {
    let mut app = full_app();
    let mut ui = Ui::default();
    press(Key::Char('f'), crate::tests::ALT, &mut ui, &app);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(finder(&ui).source, Source::Text);
    let asked = press(Key::Char('x'), Modifiers::default(), &mut ui, &app);
    let search = workspace::Command::SearchText {
        needle: "x".into(),
        only: Vec::new(),
    };
    assert!(
        asked.contains(&Command::Workspace(search)),
        "every file: {asked:?}"
    );
    let found = |path: &str, line: u32| groove_workspace_service_found(path, line);
    app.workspace.found = Some(("x".into(), vec![found("src/a.rs", 3), found("src/a.rs", 9)]));
    let lines = crate::finder::lines(&app, Source::Text, finder(&ui).input().text(), &[]);
    assert!(
        matches!(&lines[0], crate::finder::Line::Head(head) if head == "src/a.rs"),
        "{lines:?}"
    );
    assert_eq!(lines.len(), 3, "one heading, two lines");
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    let opened = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let caret = groove_types::Caret::new(8, 0);
    let open = workspace::Command::OpenFile {
        path: "src/a.rs".into(),
        at: Some(groove_types::Selection::at(caret)),
    };
    assert_eq!(opened, [Command::Workspace(open)]);
}

fn groove_workspace_service_found(
    path: &str,
    line: u32,
) -> groove_controllers::workspace_service::Found {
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
    press(Key::Char('f'), crate::tests::ALT, &mut ui, &app);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    let asked = press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(finder(&ui).source, Source::Commits);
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
fn text_searches_the_files_the_files_query_lists_and_each_source_keeps_its_own_input() {
    let mut app = full_app();
    let file = |path: &str| groove_types::FileDiff {
        path: path.into(),
        added: 0,
        deleted: 0,
        status: groove_types::FileStatus::Unchanged,
        staged: None,
    };
    app.workspace
        .set_paths(vec![file("src/a.rs"), file("src/b.rs")]);
    let mut ui = Ui::default();
    press(Key::Char('f'), crate::tests::ALT, &mut ui, &app);
    typed("b.rs", &mut ui, &app);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(finder(&ui).input().text(), "", "TEXT has its own input");
    let asked = press(Key::Char('x'), Modifiers::default(), &mut ui, &app);
    let search = workspace::Command::SearchText {
        needle: "x".into(),
        only: vec!["src/b.rs".into()],
    };
    assert!(
        asked.contains(&Command::Workspace(search)),
        "FILES' list alone: {asked:?}"
    );
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    typed("feat", &mut ui, &app);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(
        finder(&ui).input().text(),
        "",
        "a shared input starts empty"
    );
    let back = |ui: &mut Ui| {
        press(
            Key::Tab,
            crate::input::Modifiers {
                shift: true,
                ..Default::default()
            },
            ui,
            &app,
        )
    };
    back(&mut ui);
    back(&mut ui);
    assert_eq!(finder(&ui).input().text(), "x", "TEXT kept its own");
    back(&mut ui);
    assert_eq!(finder(&ui).input().text(), "b.rs", "and FILES its own");
}

#[test]
fn a_pick_comes_back_first_under_recent_before_a_letter_is_typed() {
    let mut app = full_app();
    app.session
        .open
        .push(crate::tests::open("gh-o-r-7", "Gamma"));
    let mut ui = Ui::default();
    press(Key::Char('s'), crate::tests::ALT, &mut ui, &app);
    typed("gam", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    press(Key::Char('s'), crate::tests::ALT, &mut ui, &app);
    let lines = crate::finder::lines(
        &app,
        Source::Sessions,
        "",
        finder(&ui).recent_of(Source::Sessions),
    );
    assert!(
        matches!(&lines[0], crate::finder::Line::Head(head) if head == "recent"),
        "{lines:?}"
    );
    assert!(
        matches!(&lines[1], crate::finder::Line::Hit(hit) if hit.label == "Gamma"),
        "{lines:?}"
    );
    let gammas = lines
        .iter()
        .filter(|one| matches!(one, crate::finder::Line::Hit(hit) if hit.label == "Gamma"));
    assert_eq!(gammas.count(), 1, "once, under RECENT alone");
}

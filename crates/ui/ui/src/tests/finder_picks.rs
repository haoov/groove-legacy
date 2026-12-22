//! The `?` line: a session found by its title, worktree files ranked and one opened.

use crate::Ui;
use crate::finder::line;
use crate::input::{Key, Modifiers};
use crate::tests::{full_app, press, typed};
use crate::views::session::agent_pane::Band;

fn names(app: &groove_controllers::AppState, ui: &Ui) -> Vec<String> {
    let rows = line::rows(app, &ui.recent, &ui.agent.find.text());
    rows.into_iter().map(|one| one.name).collect()
}

#[test]
fn alt_s_finds_a_session_by_its_title_and_selects_it() {
    let mut app = full_app();
    app.session
        .open
        .push(crate::tests::open("gh-o-r-7", "Gamma").into());
    let mut ui = Ui::default();
    press(Key::Char('s'), crate::tests::ALT, &mut ui, &app);
    assert_eq!(ui.agent.find.text(), "session ");
    typed("gam", &mut ui, &app);
    let picked = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let select = groove_controllers::session::Command::Select {
        session: groove_types::SessionId::new("gh-o-r-7"),
    };
    assert_eq!(picked, [groove_controllers::Command::Session(select)]);
    assert_eq!(
        ui.input(),
        Some(Band::Agent),
        "the band goes back to the agent's line"
    );
    assert_eq!(ui.agent.band, Band::Agent);
}

#[test]
fn the_find_line_ranks_the_worktree_files_and_opens_the_one_chosen() {
    let mut app = full_app();
    let file = |path: &str| groove_types::FileDiff {
        path: path.into(),
        added: 0,
        deleted: 0,
        status: groove_types::FileStatus::Modified,
        staged: None,
    };
    let paths = ["src/play.rs", "docs/layout.md", "src/layout.rs"];
    app.workspace.set_paths(paths.map(file).to_vec());
    let mut ui = Ui::default();
    let asked = press(Key::Char('f'), crate::tests::ALT, &mut ui, &app);
    let list = groove_controllers::workspace::Command::ListPaths;
    assert!(asked.contains(&groove_controllers::Command::Workspace(list)));
    typed("layout", &mut ui, &app);
    assert_eq!(
        names(&app, &ui),
        ["src/layout.rs", "docs/layout.md"],
        "names first, short first"
    );
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    let commands = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let opened: Vec<_> = commands
        .iter()
        .filter(|one| one.id() == "workspace.open_file")
        .collect();
    assert_eq!(opened.len(), 1, "the chosen file alone: {commands:?}");
    assert_eq!(ui.session.view, crate::views::session::View::Files);
    assert_eq!(ui.input(), Some(Band::Agent));
}

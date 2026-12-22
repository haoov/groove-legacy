//! The Diff tab in the modes layout: one file at a time in the middle, the change's files in
//! the sidebar as a tree or a list, and the wheel on the code.

use groove_controllers::workspace_service::{Changes, aligned};
use groove_controllers::{AppState, Command, workspace};
use groove_gfx::Fonts;
use groove_types::{FileDiff, FileStatus, WorktreeId};

use super::moded;
use crate::hit::{Hits, Target};
use crate::input::{Delta, Input};
use crate::tests::chat::talking;
use crate::tests::{all_texts, click, handle, window};
use crate::views::session::View;

/// The modes layout switched on in the config, the change of `files` read for the session's worktree.
fn changed(files: &[(&str, &str, &str)]) -> AppState {
    let mut app = talking(Vec::new());
    let read = files
        .iter()
        .map(|(path, a, b)| aligned(path, a, b))
        .collect();
    let listed = files.iter().map(|(path, ..)| FileDiff {
        path: (*path).to_string(),
        added: 2,
        deleted: 1,
        status: FileStatus::Modified,
        staged: Some(false),
    });
    let worktree = WorktreeId::new("wt-1");
    app.workspace
        .loaded(worktree, listed.collect(), Changes::new(read));
    app
}

/// The ui on `DIFF`, settled, and the focus the frame asks for applied.
fn diffing(app: &mut AppState) -> crate::Ui {
    let mut ui = moded();
    ui.session.view = View::Diff;
    ui.settle(app);
    settled(app, &ui);
    ui
}

fn settled(app: &mut AppState, ui: &crate::Ui) {
    let asked = crate::views::session::files::moded::focused(
        app,
        ui,
        groove_controllers::workspace::Slot::Worktree,
    );
    if let Some(Command::Workspace(workspace::Command::Focus { path, .. })) = asked {
        app.workspace.own.changes.focus(path);
    }
}

fn texts(app: &AppState, ui: &crate::Ui) -> (Vec<String>, Hits) {
    let (frame, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    (all_texts(&frame), hits)
}

fn two() -> AppState {
    changed(&[
        ("src/b/beta.rs", "betaold\n", "betanew\n"),
        ("src/a/alpha.rs", "alphaold\n", "alphanew\n"),
    ])
}

#[test]
fn the_middle_shows_the_first_file_alone_when_none_is_chosen() {
    let mut app = two();
    let ui = diffing(&mut app);
    assert_eq!(app.workspace.own.changes.focused(), Some("src/a/alpha.rs"));
    let (said, _) = texts(&app, &ui);
    assert!(said.iter().any(|one| one.contains("alphanew")), "{said:?}");
    assert!(!said.iter().any(|one| one.contains("betanew")), "{said:?}");
    assert!(!said.iter().any(|one| one.contains("comes to this layout")));
}

#[test]
fn a_click_on_a_file_in_the_sidebar_shows_it_in_the_middle() {
    let mut app = two();
    let mut ui = diffing(&mut app);
    let (_, hits) = texts(&app, &ui);
    let row = hits
        .rect_of(&Target::File("src/b/beta.rs".into()))
        .expect("its row");
    let asked = click(row, &mut ui, &app, &hits);
    let path = Some("src/b/beta.rs".to_string());
    assert!(
        asked.contains(&Command::Workspace(workspace::Command::Focus {
            slot: groove_controllers::workspace::Slot::Worktree,
            path: path.clone()
        }))
    );
    app.workspace.own.changes.focus(path);
    settled(&mut app, &ui);
    let (said, _) = texts(&app, &ui);
    assert!(said.iter().any(|one| one.contains("betanew")), "{said:?}");
    assert!(!said.iter().any(|one| one.contains("alphanew")), "{said:?}");
}

#[test]
fn the_sidebar_s_head_holds_the_whole_change_s_totals() {
    let mut app = two();
    let mut ui = diffing(&mut app);
    ui.split.sidebar = crate::tests::WIDE_SIDEBAR;
    let (said, _) = texts(&app, &ui);
    for one in ["DIFF · 2 files", "+4", "-2"] {
        assert!(said.iter().any(|text| text == one), "{one}: {said:?}");
    }
}

#[test]
fn the_list_switches_between_tree_and_list_by_its_right_click() {
    let mut app = two();
    let mut ui = diffing(&mut app);
    let (said, hits) = texts(&app, &ui);
    assert!(
        said.iter().any(|one| one == "src"),
        "a directory row: {said:?}"
    );
    let row = hits
        .rect_of(&Target::File("src/a/alpha.rs".into()))
        .expect("its row");
    let menu = Input::Menu {
        x: row.x + row.w / 2.0,
        y: row.y + row.h / 2.0,
    };
    handle(menu, &mut ui, &app, &hits, window());
    let (said, _) = texts(&app, &ui);
    assert!(said.iter().any(|one| one == "Show as a list"), "{said:?}");
    crate::tests::hit(&Target::MenuRow(1), &mut ui, &app);
    assert!(ui.session.flat);
    let (said, _) = texts(&app, &ui);
    assert!(
        !said.iter().any(|one| one == "src"),
        "no directory row: {said:?}"
    );
    assert!(
        said.iter().any(|one| one == "src/a"),
        "its folder: {said:?}"
    );
}

#[test]
fn a_directory_of_the_tree_folds_its_files() {
    let mut app = two();
    let mut ui = diffing(&mut app);
    let (_, hits) = texts(&app, &ui);
    let dir = hits
        .rect_of(&Target::Group("src/a".into()))
        .expect("its row");
    click(dir, &mut ui, &app, &hits);
    let (said, hits) = texts(&app, &ui);
    assert!(
        hits.rect_of(&Target::File("src/a/alpha.rs".into()))
            .is_none()
    );
    assert!(
        hits.rect_of(&Target::File("src/b/beta.rs".into()))
            .is_some()
    );
    assert!(said.iter().any(|one| one == "1 file"), "{said:?}");
}

#[test]
fn the_wheel_over_the_middle_scrolls_the_code() {
    let before: String = (0..300).map(|at| format!("line {at}\n")).collect();
    let after = before.to_uppercase();
    let mut app = changed(&[("src/long.rs", &before, &after)]);
    let mut ui = diffing(&mut app);
    let (_, hits) = texts(&app, &ui);
    let code = hits.rect_of(&Target::Code).expect("the rows");
    let wheel = Input::Scroll {
        x: code.x + code.w / 2.0,
        y: code.y + code.h / 2.0,
        delta: Delta::Pixels {
            across: 0.0,
            down: -code.h,
        },
    };
    handle(wheel, &mut ui, &app, &hits, window());
    assert!(ui.session.diff > 0.0, "the rows scrolled");
}

#[test]
fn the_file_s_head_and_its_switches_share_one_band_over_its_rows() {
    let mut app = two();
    let ui = diffing(&mut app);
    let (_, hits) = texts(&app, &ui);
    let read = hits
        .rect_of(&Target::Read("src/a/alpha.rs".into()))
        .expect("its read box");
    let view = hits
        .rect_of(&Target::Layout(groove_types::DiffView::Split))
        .expect("the views");
    let middle = |one: groove_gfx::Rect| one.y + one.h / 2.0;
    assert!(
        (middle(read) - middle(view)).abs() < 1.0,
        "one band: {read:?} {view:?}"
    );
}

#[test]
fn a_commit_says_so_over_the_file_and_offers_the_working_tree_back() {
    let mut app = two();
    let ui = diffing(&mut app);
    app.workspace.commit = Some(groove_types::CommitEntry {
        sha: "3f2a91c0".into(),
        short_sha: "3f2a91c".into(),
        message: "fix(ui): light tints\n".into(),
        author: "Alex".into(),
        at: groove_types::Timestamp::new(0),
        is_base: false,
    });
    let (said, hits) = texts(&app, &ui);
    assert!(said.iter().any(|one| one == "3f2a91c"), "{said:?}");
    let back = hits.rect_of(&Target::Working).expect("the way back");
    let mut ui = ui;
    let asked = click(back, &mut ui, &app, &hits);
    assert_eq!(
        asked.first().map(Command::id),
        Some("workspace.leave_commit")
    );
}

#[test]
fn a_press_low_on_the_sidebar_s_scrollbar_takes_the_list_to_its_end() {
    let names: Vec<String> = (0..60).map(|at| format!("src/f{at:02}.rs")).collect();
    let files: Vec<(&str, &str, &str)> = names
        .iter()
        .map(|one| (one.as_str(), "a\n", "b\n"))
        .collect();
    let mut app = changed(&files);
    let mut ui = diffing(&mut app);
    let (_, hits) = texts(&app, &ui);
    let track = hits
        .rect_of(&Target::Thumb(crate::hit::Scroller::Files))
        .expect("a scrollbar while the list runs past the sidebar");
    let mut low = track;
    low.y = track.bottom() - 1.0;
    low.h = 1.0;
    click(low, &mut ui, &app, &hits);
    let end = hits.extent(crate::hit::Scroller::Files);
    assert!(end > 0.0);
    assert_eq!(ui.offset(crate::hit::Scroller::Files), end);
}

#[test]
fn the_arrows_walk_the_sidebar_s_rows_as_it_draws_them() {
    use crate::input::{Key, Modifiers};
    let mut app = two();
    let mut ui = diffing(&mut app);
    ui.focus = crate::Focus::Sidebar;
    let (_, hits) = texts(&app, &ui);
    let mut walked = Vec::new();
    for _ in 0..6 {
        let input = Input::Key {
            key: Key::Down,
            mods: Modifiers::default(),
        };
        handle(input, &mut ui, &app, &hits, window());
        let Some(at) = crate::views::session::aside::held(&app, &ui) else {
            continue;
        };
        assert!(hits.rect_of(&at).is_some(), "a drawn row: {at:?}");
        if walked.last() != Some(&at) {
            walked.push(at);
        }
    }
    let files: Vec<&Target> = walked
        .iter()
        .filter(|one| matches!(one, Target::File(_)))
        .collect();
    assert_eq!(
        files,
        [
            &Target::File("src/a/alpha.rs".into()),
            &Target::File("src/b/beta.rs".into())
        ]
    );
}

#[test]
fn a_changed_file_s_menu_opens_it_in_split_beside_the_diff() {
    let mut app = two();
    let mut ui = diffing(&mut app);
    let (_, hits) = texts(&app, &ui);
    let row = hits
        .rect_of(&Target::File("src/a/alpha.rs".into()))
        .expect("its row");
    let menu = Input::Menu {
        x: row.x + row.w / 2.0,
        y: row.y + row.h / 2.0,
    };
    handle(menu, &mut ui, &app, &hits, window());
    let (said, _) = texts(&app, &ui);
    assert!(said.iter().any(|one| one == "Open in split"), "{said:?}");
    let sent = crate::tests::hit(&Target::MenuRow(0), &mut ui, &app);
    let open = workspace::Command::OpenFile {
        path: "src/a/alpha.rs".into(),
        at: None,
    };
    assert_eq!(sent, [Command::Workspace(open)]);
    assert_eq!(
        ui.session.shown(),
        [View::Diff, View::Files],
        "the diff, then its file"
    );
}

#[test]
fn v_and_s_on_a_changed_file_held_open_it_beside_and_below_the_diff() {
    use crate::input::{Key, Modifiers};
    let mut app = two();
    let mut ui = diffing(&mut app);
    ui.focus = crate::Focus::Sidebar;
    let alpha = Target::File("src/a/alpha.rs".into());
    let key = |key| Input::Key {
        key,
        mods: Modifiers::default(),
    };
    for _ in 0..6 {
        if crate::views::session::aside::held(&app, &ui).as_ref() == Some(&alpha) {
            break;
        }
        let (_, hits) = texts(&app, &ui);
        handle(key(Key::Down), &mut ui, &app, &hits, window());
    }
    let (_, hits) = texts(&app, &ui);
    let mut under = ui.clone();
    let sent = handle(key(Key::Char('v')), &mut ui, &app, &hits, window());
    let open = workspace::Command::OpenFile {
        path: "src/a/alpha.rs".into(),
        at: None,
    };
    assert_eq!(sent, [Command::Workspace(open)]);
    assert_eq!(ui.session.shown(), [View::Diff, View::Files]);
    assert_eq!(ui.focus, crate::Focus::Middle, "the file has the keys");
    under.session.split(true, &[View::Diff, View::Agent]);
    handle(key(Key::Char('s')), &mut under, &app, &hits, window());
    let shown = under.session.shown();
    assert_eq!(shown.len(), 3, "s cuts the pane with the keys: {shown:?}");
    assert_eq!(under.session.view, View::Files);
    assert_eq!(keyed_cut(&ui.session.panes), Some(true), "v cuts beside");
    assert_eq!(keyed_cut(&under.session.panes), Some(false), "s cuts below");
}

/// Which way the cut holding the pane with the keys runs.
fn keyed_cut(pane: &crate::panes::Pane) -> Option<bool> {
    let crate::panes::Pane::Cut(cut) = pane else {
        return None;
    };
    match cut.second == crate::panes::Pane::Keyed {
        true => Some(cut.beside),
        false => keyed_cut(&cut.first).or_else(|| keyed_cut(&cut.second)),
    }
}

#[test]
fn colon_open_beside_opens_the_row_held_before_the_line_in_a_pane_cut_beside() {
    let mut app = two();
    let mut ui = diffing(&mut app);
    ui.focus = crate::Focus::Sidebar;
    let alpha = Target::File("src/a/alpha.rs".into());
    let typed = |text: &str, ui: &mut crate::Ui| {
        for one in text.chars() {
            let (_, hits) = texts(&app, ui);
            handle(crate::tests::typed_key(one), ui, &app, &hits, window());
        }
    };
    for _ in 0..6 {
        if crate::views::session::aside::held(&app, &ui).as_ref() == Some(&alpha) {
            break;
        }
        typed("j", &mut ui);
    }
    typed(":open beside\n", &mut ui);
    assert_eq!(ui.session.shown(), [View::Diff, View::Files]);
    assert_eq!(ui.focus, crate::Focus::Middle, "the file has the keys");
}

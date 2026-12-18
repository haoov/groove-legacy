//! A long file lays each line once: none on a still frame, only what an edit or a scroll made new.

use groove_controllers::AppState;
use groove_types::{Caret, Edit, Motion};

use crate::tests::{full_app, on_file, shows, window};
use crate::views::session::diff::lined::built_rows;
use crate::views::session::diff::shown::laid_lines;
use crate::{Ui, view};

/// A python file of `classes` classes, six lines each, the caret in sight.
fn python(classes: usize) -> (AppState, Ui) {
    let body: String = (0..classes)
        .map(|at| format!("class C{at}:\n    def f(self, x):\n        return {at}\n\n\n\n"))
        .collect();
    let mut app = full_app();
    shows(&mut app, "src/a.py", &body, &body);
    app.workspace
        .edit(&Edit::Move(Motion::To(Caret::new(6, 7))));
    (app, on_file())
}

/// How many lines one frame laid, and how many it built as rows of the grid.
fn laid(app: &AppState, ui: &mut Ui) -> (usize, usize) {
    let before = (laid_lines(), built_rows());
    ui.settle(app);
    _ = view(app, ui, window(), &mut groove_gfx::Fonts::embedded());
    (laid_lines() - before.0, built_rows() - before.1)
}

/// The parse a job hands back, landed on the open buffer.
fn parsed(app: &mut AppState) {
    let worktree = app.workspace.worktree.clone().expect("a worktree");
    let doc = app.workspace.active().expect("open").new.document().clone();
    let read = groove_controllers::workspace_service::derived("src/a.py", &doc, doc.clone());
    let revision = app.workspace.active().expect("open").new.revision();
    app.workspace
        .derived((&worktree, "src/a.py"), read, revision);
}

#[test]
fn a_still_frame_of_a_long_file_lays_no_line() {
    let (app, mut ui) = python(2_000);
    let first = laid(&app, &mut ui);
    assert!(first.0 > 0, "the first frame lays the lines in sight");
    assert_eq!(first.1, first.0, "and builds their rows");
    assert_eq!(laid(&app, &mut ui), (0, 0));
}

#[test]
fn a_keystroke_lays_its_line_alone_and_a_parse_that_changes_no_colour_lays_none() {
    let (mut app, mut ui) = python(2_000);
    laid(&app, &mut ui);
    app.workspace.edit(&Edit::Insert("y".into()));
    assert_eq!(laid(&app, &mut ui), (1, 1));
    parsed(&mut app);
    assert_eq!(laid(&app, &mut ui), (0, 0));
}

#[test]
fn a_new_line_lays_the_two_lines_it_made_and_none_after() {
    let (mut app, mut ui) = python(2_000);
    laid(&app, &mut ui);
    app.workspace.edit(&Edit::Newline);
    assert_eq!(laid(&app, &mut ui), (2, 2));
}

#[test]
fn a_scroll_of_a_long_file_lays_only_the_lines_new_to_the_sight() {
    let (app, mut ui) = python(2_000);
    laid(&app, &mut ui);
    let line = window().tokens().line;
    *ui.session.scroll_mut() += line * 10.0;
    let (new, built) = laid(&app, &mut ui);
    assert!((10..=11).contains(&new), "{new} lines laid for 10 scrolled");
    assert_eq!(built, new, "and only their rows built");
}

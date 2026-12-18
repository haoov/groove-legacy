//! A long diff lays each row once: none on a still frame, only the edited line's after a keystroke.

use groove_controllers::AppState;
use groove_types::{Caret, DiffView, Edit, Motion};

use crate::tests::{full_app, shows, window};
use crate::views::session::diff::diffed::laid_items;
use crate::views::session::{Face, View};
use crate::{Ui, view};

/// A python file of `classes` classes, the first two changed, the caret on the first change.
fn python(classes: usize, layout: DiffView) -> (AppState, Ui) {
    let class = |at: usize, new: bool| {
        let back = if new && at < 2 {
            format!("{at} + 1")
        } else {
            at.to_string()
        };
        format!("class C{at}:\n    def f(self, x):\n        return {back}\n\n")
    };
    let old: String = (0..classes).map(|at| class(at, false)).collect();
    let new: String = (0..classes).map(|at| class(at, true)).collect();
    let mut app = full_app();
    shows(&mut app, "src/a.py", &old, &new);
    app.workspace
        .edit(&Edit::Move(Motion::To(Caret::new(2, 10))));
    let mut ui = Ui {
        focus: crate::Focus::Middle,
        ..Ui::default()
    };
    ui.session.view = View::Diff;
    crate::tests::set_face(&mut ui, Face::Stream(layout));
    (app, ui)
}

/// How many of the diff's rows one frame laid, no check of the grid counted.
fn laid(app: &AppState, ui: &mut Ui) -> usize {
    let before = laid_items();
    ui.settle(app);
    let frame = || view(app, ui, window(), &mut groove_gfx::Fonts::embedded());
    _ = crate::views::grid::sound::unchecked(frame);
    laid_items() - before
}

#[test]
fn a_still_frame_of_a_long_diff_lays_no_row() {
    for layout in [DiffView::Inline, DiffView::Split] {
        let (app, mut ui) = python(2_000, layout);
        assert!(
            laid(&app, &mut ui) > 0,
            "the first frame lays the rows in sight"
        );
        assert_eq!(laid(&app, &mut ui), 0, "{layout:?}");
    }
}

#[test]
fn a_keystroke_in_a_diffed_line_lays_that_line_s_rows_alone() {
    let (mut app, mut ui) = python(2_000, DiffView::Inline);
    laid(&app, &mut ui);
    app.workspace.edit(&Edit::Insert("y".into()));
    assert_eq!(laid(&app, &mut ui), 1);
}

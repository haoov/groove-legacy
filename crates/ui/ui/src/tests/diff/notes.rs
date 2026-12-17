//! A thread drawn in the surface, under the line it hangs on.

use groove_types::{Anchor, Note, Said, Timestamp};

use super::*;

mod folds;
mod labels;
mod lines;
mod tiles;

/// One note on `line` of the open file, said by `author`.
fn note(line: u32, author: &str, body: &str) -> Note {
    Note {
        thread: "t1".into(),
        anchor: Some(Anchor::line("src/lib.rs", line)),
        resolved: false,
        said: vec![said(author, body)],
    }
}

fn said(author: &str, body: &str) -> Said {
    Said {
        author: author.to_string(),
        body: body.to_string(),
        at: Timestamp::new(0),
    }
}

/// The app with those notes on the open file.
fn noted(notes: Vec<Note>) -> AppState {
    let mut app = opened();
    app.delivery.shown = notes;
    app
}

fn in_editor(app: &AppState) -> Vec<String> {
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    row_texts(app, &ui)
}

#[test]
fn a_note_draws_under_the_line_it_was_left_on() {
    let app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    let drawn = in_editor(&app);
    let at = |text: &str| drawn.iter().position(|one| one == text);
    let line = at("fn TWO() {}").or_else(|| at("TWO")).expect("the line");
    let words = at("this leaks").expect("the note");
    assert!(words > line, "the note stands under its line: {drawn:?}");
    assert_eq!(at("reviewer").map(|one| one < words), Some(true));
}

#[test]
fn each_comment_opens_on_a_header_that_names_who_and_its_label() {
    let mut one = note(1, "Marie Dupont", "issue (blocking): this leaks");
    one.said.push(said("haoov", "fixed"));
    let drawn = in_editor(&noted(vec![one]));
    let at = |text: &str| drawn.iter().position(|one| one == text);
    let header = ["■", "Marie Dupont", "issue", "(blocking)"].map(&at);
    assert!(header.iter().all(Option::is_some), "{drawn:?}");
    let words = at("this leaks").expect("the words, their label off");
    assert!(header.iter().all(|one| one.is_some_and(|one| one < words)));
    let reply = at("└").expect("the reply's own header");
    assert!(at("haoov").is_some_and(|one| one > reply) && at("fixed") > Some(reply));
    assert!(
        !drawn.iter().any(|one| one.contains("issue (blocking)")),
        "{drawn:?}"
    );
}

#[test]
fn a_note_takes_a_row_of_the_surface() {
    let bare = opened();
    let app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    assert_eq!(
        crate::views::session::diff::rows_of(&app, &ui, drawn_cols(&app, &ui)),
        crate::views::session::diff::rows_of(&bare, &ui, drawn_cols(&bare, &ui)) + 4,
        "its head, its words, its keys, a blank under them"
    );
}

#[test]
fn a_thread_takes_a_header_and_a_row_for_every_comment_of_it() {
    let mut one = note(1, "reviewer", "issue: this leaks");
    one.said.push(said("haoov", "fixed"));
    let bare = opened();
    let app = noted(vec![one]);
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    assert_eq!(
        crate::views::session::diff::rows_of(&app, &ui, drawn_cols(&app, &ui)),
        crate::views::session::diff::rows_of(&bare, &ui, drawn_cols(&bare, &ui)) + 6,
        "a head and a row for each comment, the keys, a blank under them"
    );
    let drawn = in_editor(&app);
    assert!(drawn.iter().any(|one| one == "fixed"), "{drawn:?}");
}

#[test]
fn a_note_pushes_the_lines_under_it_down() {
    let app = noted(vec![note(0, "reviewer", "issue: this leaks")]);
    let drawn = in_editor(&app);
    let at = |text: &str| drawn.iter().position(|one| one == text);
    let words = at("this leaks").expect("the note");
    let after = at("TWO").expect("the line under it");
    assert!(after > words, "the note pushes the rows down: {drawn:?}");
}

#[test]
fn a_note_on_another_file_draws_nothing_here() {
    let mut one = note(1, "reviewer", "issue: this leaks");
    one.anchor = Some(Anchor::line("other.rs", 1));
    let app = noted(vec![one]);
    let drawn = in_editor(&app);
    assert!(!drawn.iter().any(|one| one == "this leaks"), "{drawn:?}");
}

#[test]
fn a_note_beyond_the_file_draws_nothing() {
    let app = noted(vec![note(900, "reviewer", "issue: this leaks")]);
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    assert_eq!(
        crate::views::session::diff::rows_of(&app, &ui, drawn_cols(&app, &ui)),
        crate::views::session::diff::rows_of(&opened(), &ui, drawn_cols(&opened(), &ui))
    );
}

#[test]
fn a_note_draws_in_the_diff_views_too() {
    let app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    for view in [DiffView::Inline, DiffView::Split] {
        let drawn = in_view(&app, crate::views::session::Face::Stream(view));
        assert!(
            drawn.iter().any(|one| one.starts_with("this l")),
            "{view:?}: {drawn:?}"
        );
    }
}

#[test]
fn a_click_on_a_note_moves_no_caret() {
    let app = noted(vec![note(0, "reviewer", "issue: this leaks")]);
    let line_at = |row| {
        crate::views::session::diff::line_at(
            &app,
            &on_diff(),
            (
                crate::views::session::Face::File,
                drawn_cols(&app, &on_diff()),
            ),
            row,
        )
    };
    for row in 1..=4 {
        assert_eq!(line_at(row), None, "row {row} is the note left on row 0");
    }
    assert_eq!(
        line_at(5),
        Some(("src/lib.rs".to_string(), 1, 0)),
        "the line after it is the file's second"
    );
}

#[test]
fn a_thread_s_mark_stands_on_the_code_s_column_and_its_words_and_keys_two_cells_in() {
    let app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    let ui = on_diff();
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let code = hits.rect_of(&Target::Code).expect("the rows");
    let x_of = |text: &str| {
        frame
            .layers()
            .iter()
            .flat_map(|layer| layer.texts.iter())
            .find(|run| run.text == text && code.contains(run.x, run.y))
            .map(|run| run.x)
            .unwrap_or_else(|| panic!("{text} is drawn"))
    };
    let chars = hits.chars(hits.laid());
    assert_eq!(x_of("■"), chars.left, "the mark on the code's own column");
    let words = chars.left + 2.0 * chars.advance;
    assert!(
        (x_of("this leaks") - words).abs() < 0.5,
        "the words two cells in"
    );
    let reply = hits
        .rect_of(&Target::Note("t1".into(), crate::hit::NoteButton::Reply))
        .expect("the reply key");
    let resolve = hits
        .rect_of(&Target::Note("t1".into(), crate::hit::NoteButton::Resolve))
        .expect("the resolve key");
    assert!((reply.x - words).abs() < 0.5, "the keys under the words");
    assert!(resolve.x > reply.right(), "resolve after reply");
}

#[test]
fn a_line_carrying_a_note_takes_its_own_ground() {
    let grounds = |app: &AppState| {
        let styles = groove_ui_kit::base::style::Styles::new(app.config.theme(), Tokens::new(1.0));
        let ui = on_diff();
        let (frame, _) = view(app, &ui, window(), &mut Fonts::embedded());
        frame
            .layers()
            .iter()
            .flat_map(|layer| layer.quads.iter())
            .filter(|quad| quad.color == styles.noted())
            .count()
    };
    assert_eq!(grounds(&opened()), 0, "no note, no ground");
    assert_eq!(
        grounds(&noted(vec![note(1, "reviewer", "issue")])),
        1,
        "the line it is on"
    );
}

#[test]
fn a_button_under_the_pointer_takes_a_rounded_ground() {
    let app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    let styles = groove_ui_kit::base::style::Styles::new(app.config.theme(), Tokens::new(1.0));
    let resolve = Target::Note("t1".into(), crate::hit::NoteButton::Resolve);
    let grounds = |ui: &Ui| {
        let (frame, hits) = view(&app, ui, window(), &mut Fonts::embedded());
        let at = hits.rect_of(&resolve).expect("the resolve button");
        frame
            .layers()
            .iter()
            .flat_map(|layer| layer.quads.iter())
            .filter(|quad| {
                quad.color == styles.glass_hover() && crate::tests::same_rect(quad.rect, at)
            })
            .count()
    };
    let ui = on_diff();
    assert_eq!(grounds(&ui), 0, "nothing is under the pointer");
    let mut on_it = on_diff();
    on_it.hover = Some(resolve.clone());
    assert_eq!(grounds(&on_it), 1, "the one it stands on");
}

#[test]
fn a_commit_shows_none_of_the_threads() {
    let mut app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    let ui = on_diff();
    app.workspace.commit = Some(groove_types::CommitEntry {
        sha: "abc".into(),
        short_sha: "abc".into(),
        message: "feat: one".into(),
        author: "T".into(),
        at: Timestamp::new(0),
        is_base: false,
    });
    assert_eq!(
        crate::views::session::diff::rows_of(&app, &ui, drawn_cols(&app, &ui)),
        crate::views::session::diff::rows_of(&opened(), &ui, drawn_cols(&opened(), &ui)),
        "a thread stands on the working tree's lines, not a commit's"
    );
    let drawn = in_editor(&app);
    assert!(
        !drawn.iter().any(|one| one.contains("this leaks")),
        "{drawn:?}"
    );
}

#[test]
fn a_draft_finding_stands_under_its_line_in_the_accent_to_edit_or_drop() {
    let mut draft = note(1, "your draft", "issue (blocking): this leaks");
    draft.thread = "draft:0".into();
    let app = noted(vec![draft]);
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    let (frame, hits) = view_of(&app, &ui);
    let said = frame.layers().iter().flat_map(|layer| layer.texts.iter());
    assert!(
        said.clone().any(|one| one.text == "drafted · not posted"),
        "it says it is not posted"
    );
    let button = |which| crate::hit::Target::Note("draft:0".into(), which);
    let drop = hits
        .rect_of(&button(crate::hit::NoteButton::Resolve))
        .expect("drop");
    let sent = click(drop, &mut ui, &app, &hits);
    let dropped = groove_controllers::delivery::Command::Draft(
        groove_controllers::delivery::DraftAct::Drop(0),
    );
    assert_eq!(sent, [groove_controllers::Command::Delivery(dropped)]);
    let edit = hits
        .rect_of(&button(crate::hit::NoteButton::Reply))
        .expect("edit");
    click(edit, &mut ui, &app, &hits);
    let draft = ui.session.noting.as_ref().expect("the box under it");
    assert_eq!(
        draft.drafted,
        Some(crate::views::session::Drafted::Finding(0))
    );
    assert_eq!(draft.buffer.text(), "issue (blocking): this leaks");
}

#[test]
fn j_holds_a_thread_s_rows_where_r_replies_and_then_steps_to_the_next_line() {
    let mut app = noted(vec![note(1, "reviewer", "issue: this leaks")]);
    let open = app.workspace.active_mut().expect("the open file");
    open.new
        .edit(&groove_types::Edit::Move(groove_types::Motion::To(
            groove_types::Caret::new(1, 0),
        )));
    let mut ui = on_diff();
    (ui.session.view, ui.focus) = (crate::views::session::View::Files, crate::Focus::Middle);
    let key = |c, ui: &mut Ui| {
        crate::tests::press(crate::input::Key::Char(c), Default::default(), ui, &app)
    };
    assert_eq!(key('j', &mut ui), Vec::new(), "the thread's head held");
    assert!(crate::views::session::diff::held(&app, &ui).is_some());
    key('r', &mut ui);
    let noting = ui.session.noting.as_ref().expect("a reply opened");
    assert_eq!(noting.thread, "t1");
    *ui.session.noting = None;
    let moved = (0..4)
        .map(|_| key('j', &mut ui))
        .find(|one| !one.is_empty());
    let to = groove_types::Edit::Move(groove_types::Motion::To(groove_types::Caret::new(2, 0)));
    let to = vec![groove_controllers::Command::Workspace(
        groove_controllers::workspace::Command::Edit(to),
    )];
    assert_eq!(moved, Some(to), "past the thread, the next line");
}

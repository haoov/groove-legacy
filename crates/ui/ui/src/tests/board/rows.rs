//! A row's menu on each list, and the starts it runs in the background.

use groove_controllers::{delivery, session, task};

use super::*;

/// The right button on the first row of `list`: the menu's lines, and the ui it left.
fn menu_of(app: &AppState, list: List) -> (Ui, Vec<String>) {
    let mut ui = on(list);
    let (_, hits) = render(app, &ui, window());
    let row = hits.rect_of(&Target::BoardRow(0)).expect("a first row");
    let at = Input::Menu {
        x: row.x + row.w / 2.0,
        y: row.y + row.h / 2.0,
    };
    handle(at, &mut ui, app, &hits, window());
    let lines = match ui.menu().map(|one| &one.of) {
        Some(crate::Of::Board(rows)) => rows.iter().map(|one| one.label.to_string()).collect(),
        other => panic!("the row's menu, not {other:?}"),
    };
    (ui, lines)
}

/// Line `at` of the menu open in `ui`, picked.
fn picked(app: &AppState, ui: &mut Ui, at: usize) -> Vec<Command> {
    let (_, hits) = render(app, ui, window());
    let line = hits.rect_of(&Target::MenuRow(at)).expect("the line");
    click(line, ui, app, &hits)
}

#[test]
fn live_s_menu_opens_the_session_its_task_or_deletes_it_locally() {
    let mut app = filled();
    let (_, lines) = menu_of(&app, List::Live);
    assert_eq!(lines, ["Open", "Delete locally"], "an explorer has no task");
    app.session.living[0].session.task = Some(ExternalId::new("github.com/a/b#1"));
    app.task.tasks[0].url = Some("https://github.com/a/b/issues/1".into());
    let (mut ui, lines) = menu_of(&app, List::Live);
    assert_eq!(
        lines,
        ["Open", "Open the task on its source", "Delete locally"]
    );
    let sent = picked(&app, &mut ui, 2);
    let away = session::Command::DeleteLocal {
        session: groove_types::SessionId::new("a"),
    };
    assert_eq!(sent, [Command::Session(away)]);
    assert!(ui.board.open, "the panel stays");
}

#[test]
fn up_next_s_menu_starts_the_task_in_the_background_or_opens_it_in_the_browser() {
    let mut app = filled();
    app.task.tasks[0].url = Some("https://github.com/a/b/issues/1".into());
    let (mut ui, lines) = menu_of(&app, List::Next);
    assert_eq!(lines, ["Start the task", "Open in the browser"]);
    let sent = picked(&app, &mut ui, 0);
    let start = task::Command::Start {
        short_id: "gh-a-b-1".into(),
        beside: true,
    };
    assert_eq!(
        sent,
        [Command::Task(start)],
        "the task.start brief, start-task"
    );
    assert!(ui.board.open, "the panel stays");
    let (_, sent) = entered(&app, List::Next, Modifiers::default());
    assert_eq!(ids(&sent), ["task.start"], "Enter starts it too");
}

#[test]
fn review_s_menu_opens_the_review_co_reviews_it_adds_it_here_or_opens_the_forge() {
    let app = filled();
    let (mut ui, lines) = menu_of(&app, List::Review);
    assert_eq!(
        lines,
        [
            "Open the review",
            "Co-review in the background",
            "Add to this session",
            "Open on the forge"
        ]
    );
    let sent = picked(&app, &mut ui, 1);
    let co = session::Command::CoReview {
        project: "acme/groove".into(),
        iid: 7,
    };
    assert_eq!(sent, [Command::Session(co)], "the co-review brief");
    assert!(ui.board.open, "the panel stays");
    let (mut ui, _) = menu_of(&app, List::Review);
    let url = "https://github.com/acme/groove/pull/7".to_string();
    let forge = delivery::Command::BrowseMr { url };
    assert_eq!(picked(&app, &mut ui, 3), [Command::Delivery(forge)]);
    let (mut ui, _) = menu_of(&app, List::Review);
    let join = session::Command::JoinReview {
        project: "acme/groove".into(),
        iid: 7,
    };
    assert_eq!(picked(&app, &mut ui, 2), [Command::Session(join)]);
    assert!(!ui.board.open, "the panel goes, the session stays in front");
}

#[test]
fn the_skills_the_starts_send_are_start_task_and_co_review() {
    assert_eq!(session::CO_REVIEW, "/groove:co-review");
    assert_eq!(task::START_TASK, "/groove:start-task");
}

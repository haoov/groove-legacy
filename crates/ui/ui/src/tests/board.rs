//! The board: a panel over the session, one list at a time, and how it opens and closes.

mod lists;
mod rows;
mod sorting;

use groove_controllers::task_service::Placed;
use groove_controllers::{AppState, Command};
use groove_gfx::Fonts;
use groove_types::{ExternalId, Forge, ReviewMr, Timestamp};

use crate::hit::{Hits, Target};
use crate::input::{Input, Key, Modifiers, handle};
use crate::tests::{ALT, click, full_app, press, render, task, window};
use crate::views::board::List;
use crate::{Ui, view};

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    shift: false,
    alt: false,
};

/// The ui with the board open on `list`.
fn on(list: List) -> Ui {
    let mut ui = Ui::default();
    ui.board.open = true;
    ui.board.list = list;
    ui
}

/// One MR waiting on the user, last changed `ago` seconds before the epoch.
fn asked(project: &str, iid: u64, title: &str, ago: i64) -> ReviewMr {
    ReviewMr {
        forge: Forge::Github,
        project: project.into(),
        iid,
        title: title.into(),
        author: "someone".into(),
        source_branch: "fix/one".into(),
        target_branch: "main".into(),
        draft: false,
        web_url: format!("https://github.com/{project}/pull/{iid}"),
        updated_at: Timestamp::new(-ago),
        local_path: None,
        approved: false,
        review: None,
    }
}

/// The fixture with three tasks up next and two MRs to review.
fn filled() -> AppState {
    let mut app = full_app();
    *app.task.tasks = vec![
        task("gh-a-b-1", "waiting one", "github.com/a/b#1"),
        task("gh-a-b-2", "waiting two", "github.com/a/b#2"),
        task("gh-a-b-3", "waiting three", "github.com/a/b#3"),
    ];
    *app.delivery.reviews = vec![
        asked("acme/groove", 7, "fix(forge): read the checks", 3600),
        asked("acme/other", 12, "feat: a thing", 7200),
    ];
    app
}

fn ids(commands: &[Command]) -> Vec<&'static str> {
    commands.iter().map(Command::id).collect()
}

const READS: [&str; 4] = [
    "session.list",
    "task.load",
    "delivery.review_queue",
    "agent.list_skills",
];

#[test]
fn alt_b_opens_the_board_over_the_session_and_escape_closes_it_with_the_session_unchanged() {
    let app = filled();
    let mut ui = Ui::default();
    let before = (app.session.selected.clone(), ui.session.view, ui.focus);
    let opened = press(Key::Char('b'), ALT, &mut ui, &app);
    assert!(ui.board.open);
    assert_eq!(ids(&opened), READS, "its lists are read again");
    let (texts, _) = render(&app, &ui, window());
    assert!(
        texts.iter().any(|t| t == "Alpha"),
        "the session stays under it"
    );
    assert!(press(Key::Escape, Modifiers::default(), &mut ui, &app).is_empty());
    assert!(!ui.board.open);
    assert_eq!(
        (app.session.selected.clone(), ui.session.view, ui.focus),
        before
    );
}

#[test]
fn the_agent_s_line_stays_under_the_board_and_leaves_it_the_keys() {
    let app = filled();
    let mut ui = Ui::default();
    press(Key::Char('a'), ALT, &mut ui, &app);
    assert!(ui.on_line(), "the agent's line has the keys");
    press(Key::Char('b'), ALT, &mut ui, &app);
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        hits.rect_of(&Target::Prompt).is_none(),
        "not over the board"
    );
    press(Key::Char('x'), Modifiers::default(), &mut ui, &app);
    assert!(ui.agent.line().is_empty(), "the board took the key");
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert!(ui.on_line(), "back with the board closed");
}

#[test]
fn tab_walks_the_lists_and_shift_tab_walks_back() {
    let app = filled();
    let mut ui = on(List::Next);
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.board.list, List::Review);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.board.list, List::Next, "round again");
    press(Key::Tab, shift, &mut ui, &app);
    assert_eq!(ui.board.list, List::Review);
}

#[test]
fn the_head_holds_each_list_and_its_count_as_tabs() {
    let app = filled();
    let (texts, hits) = render(&app, &on(List::Next), window());
    for tab in ["UP NEXT 3", "REVIEW 2"] {
        assert!(texts.iter().any(|t| t == tab), "{tab}: {texts:?}");
    }
    assert!(
        !texts.iter().any(|t| t.starts_with("LIVE")),
        "no LIVE: the finder reaches the sessions"
    );
    let mut ui = on(List::Next);
    let review = hits
        .rect_of(&Target::BoardList(List::Review))
        .expect("its tab");
    click(review, &mut ui, &app, &hits);
    assert_eq!(ui.board.list, List::Review);
}

#[test]
fn each_list_heads_its_columns_in_small_capitals() {
    let app = filled();
    let heads = [
        (
            List::Next,
            ["#", "TICKET", "PRIORITY", "SIZE", "SOURCE"].as_slice(),
        ),
        (
            List::Review,
            ["TITLE", "PROJECT", "AUTHOR", "REVIEWERS", "UPDATED"].as_slice(),
        ),
    ];
    for (list, labels) in heads {
        let (texts, _) = render(&app, &on(list), window());
        for label in labels {
            assert!(
                texts.iter().any(|t| t == label),
                "{list:?} {label}: {texts:?}"
            );
        }
    }
    let (texts, _) = render(&app, &on(List::Next), window());
    for cell in ["1", "waiting one", "high", "4h", "github #1"] {
        assert!(texts.iter().any(|t| t == cell), "{cell}: {texts:?}");
    }
}

#[test]
fn ctrl_f_opens_the_find_row_and_its_words_narrow_the_rows_by_title() {
    let app = filled();
    let mut ui = on(List::Next);
    press(Key::Char('f'), CTRL, &mut ui, &app);
    assert!(ui.board.find.as_ref().is_some_and(|one| one.typing));
    crate::tests::typed("thr", &mut ui, &app);
    let (texts, _) = render(&app, &ui, window());
    assert!(texts.iter().any(|t| t == "waiting three"), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "waiting one"), "{texts:?}");
    assert!(texts.iter().any(|t| t == "1 of 3"), "{texts:?}");
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert!(
        ui.board.find.is_none() && ui.board.open,
        "Escape lets the find go first"
    );
}

#[test]
fn a_paste_on_the_board_lands_in_its_find_row_and_narrows_the_rows() {
    let app = filled();
    let mut ui = on(List::Next);
    let (_, hits) = render(&app, &ui, window());
    handle(Input::Paste("thr".into()), &mut ui, &app, &hits, window());
    assert!(ui.board.find.as_ref().is_some_and(|one| one.typing));
    let (texts, _) = render(&app, &ui, window());
    assert!(texts.iter().any(|t| t == "waiting three"), "{texts:?}");
    assert!(!texts.iter().any(|t| t == "waiting one"), "{texts:?}");
}

/// Enter on the first row of `list`, with `mods`.
fn entered(app: &AppState, list: List, mods: Modifiers) -> (Ui, Vec<Command>) {
    let mut ui = on(list);
    press(Key::Down, Modifiers::default(), &mut ui, app);
    let sent = press(Key::Enter, mods, &mut ui, app);
    (ui, sent)
}

#[test]
fn enter_opens_the_row_and_switches_to_it_and_ctrl_enter_opens_it_in_the_background() {
    let app = filled();
    let cases = [
        (List::Next, "task.start", "task.start"),
        (List::Review, "session.open_review", "session.review_beside"),
    ];
    for (list, switched, background) in cases {
        let (ui, sent) = entered(&app, list, Modifiers::default());
        assert_eq!(ids(&sent), [switched], "{list:?}");
        assert!(!ui.board.open, "Enter goes to the session");
        let (ui, sent) = entered(&app, list, CTRL);
        assert_eq!(ids(&sent), [background], "{list:?}");
        assert!(ui.board.open, "ctrl+Enter keeps the panel");
    }
    let (_, sent) = entered(&app, List::Next, Modifiers::default());
    let switched = matches!(
        sent.first(),
        Some(Command::Task(groove_controllers::task::Command::Start {
            beside: false,
            ..
        }))
    );
    assert!(
        switched,
        "Enter starts the task and switches to it: {sent:?}"
    );
}

#[test]
fn a_click_on_a_review_opens_it_and_ctrl_click_opens_it_in_the_background() {
    let app = filled();
    let mut ui = on(List::Review);
    let (_, hits) = render(&app, &ui, window());
    let row = hits
        .rect_of(&Target::BoardRow(0))
        .expect("the first review");
    let (x, y) = (row.x + row.w / 2.0, row.y + row.h / 2.0);
    let pressed = |ui: &mut Ui, hits: &Hits, mods| {
        handle(Input::Press { x, y, mods }, ui, &app, hits, window())
    };
    let sent = pressed(&mut ui, &hits, CTRL);
    assert_eq!(
        sent,
        [Command::Session(
            groove_controllers::session::Command::ReviewBeside {
                project: "acme/groove".into(),
                iid: 7,
            }
        )],
        "the newest first"
    );
    assert!(ui.board.open);
    pressed(&mut ui, &hits, Modifiers::default());
    assert!(!ui.board.open);
}

#[test]
fn alt_arrows_move_the_selected_task_in_the_user_s_order() {
    let app = filled();
    let mut ui = on(List::Next);
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    let sent = press(Key::Down, ALT, &mut ui, &app);
    let landing = |id: &str, before: Option<&str>| {
        Command::Task(groove_controllers::task::Command::Plan(
            groove_controllers::task::Landing {
                external_id: ExternalId::new(id),
                before: before.map(ExternalId::new),
            },
        ))
    };
    assert_eq!(
        sent,
        [landing("github.com/a/b#1", Some("github.com/a/b#3"))]
    );
    let mut app = app;
    app.task.plan = ["#2", "#1", "#3"]
        .map(|id| Placed::new(ExternalId::new(format!("github.com/a/b{id}"))))
        .to_vec()
        .into();
    let held = crate::views::board::selected(&app, &ui);
    assert_eq!(held, Some(1), "the selection follows the task");
    let sent = press(Key::Up, ALT, &mut ui, &app);
    assert_eq!(
        sent,
        [landing("github.com/a/b#1", Some("github.com/a/b#2"))]
    );
}

#[test]
fn the_panel_holds_no_icon_but_the_sort_caret_and_no_attention_text() {
    let mut app = filled();
    app.task.tasks[0].dates.due = Some(Timestamp::now().day().plus_days(-2));
    for list in List::ALL {
        let ui = on(list);
        let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
        let panel = hits.rect_of(&Target::BoardPanel).expect("the panel");
        let over = frame
            .layers()
            .iter()
            .skip_while(|layer| !layer.quads.iter().any(|one| one.rect == panel));
        let icons = over.flat_map(|layer| layer.icons.iter());
        let inside = icons.filter(|one| panel.contains(one.rect.x + 1.0, one.rect.y + 1.0));
        let marks: Vec<_> = inside.map(|one| one.icon).collect();
        let sorting = [groove_gfx::Icon::CaretDown];
        assert!(
            marks.iter().all(|one| sorting.contains(one)),
            "{list:?}: only the header's sort caret, {marks:?}"
        );
        let texts = crate::tests::all_texts(&frame);
        let said = [
            "overdue",
            "due ",
            "waiting 5d",
            "CI failed",
            "changes requested",
        ];
        assert!(
            !texts.iter().any(|t| said.iter().any(|one| t.contains(one))),
            "{texts:?}"
        );
    }
}

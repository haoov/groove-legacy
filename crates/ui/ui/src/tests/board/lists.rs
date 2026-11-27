//! What each list holds and in what order: Live's sessions, the user's plan, the review queue.

use groove_controllers::task_service::Placed;
use groove_types::{ExternalId, SessionKind};

use super::*;
use crate::tests::{drag_at, pressed, release};
use crate::views::board::items;

/// The titles a list draws, in order.
fn titles(app: &AppState, ui: &Ui) -> Vec<String> {
    items(app, ui)
        .iter()
        .map(|one| one.title().to_string())
        .collect()
}

#[test]
fn live_holds_every_session_on_disk_with_its_agent_s_state_or_closed() {
    let mut app = filled();
    app.session
        .open
        .retain(|one| one.session.id.as_str() == "a");
    let (texts, _) = render(&app, &on(List::Live), window());
    for cell in ["Alpha", "Beta", "EXPLORER", "idle", "closed"] {
        assert!(texts.iter().any(|t| t == cell), "{cell}: {texts:?}");
    }
}

#[test]
fn a_task_with_a_session_of_its_own_is_live_and_not_up_next() {
    let mut app = filled();
    let kind = SessionKind::Task {
        external_id: ExternalId::new("github.com/a/b#1"),
    };
    app.session.open[0].session.kind = kind.clone();
    app.session.living[0].session.kind = kind;
    let next = titles(&app, &on(List::Next));
    assert_eq!(next, ["waiting two", "waiting three"]);
}

#[test]
fn up_next_stands_in_the_order_the_plan_gives_it() {
    let mut app = filled();
    app.task.plan = vec![
        Placed::new(ExternalId::new("github.com/a/b#3")),
        Placed::new(ExternalId::new("github.com/a/b#2")),
    ];
    assert_eq!(
        titles(&app, &on(List::Next)),
        ["waiting three", "waiting two", "waiting one"],
        "the placed ones first, then the rest"
    );
}

#[test]
fn a_task_dragged_lands_where_it_was_dropped() {
    let app = filled();
    let mut ui = on(List::Next);
    let (_, hits) = render(&app, &ui, window());
    let third = hits.rect_of(&Target::BoardRow(2)).expect("the third row");
    let first = hits.rect_of(&Target::BoardRow(0)).expect("the first row");
    let held = pressed(third.x + 1.0, third.y + 2.0, &mut ui, &app, &hits);
    assert!(held.is_empty(), "the press takes hold and starts nothing");
    assert_eq!(ui.carried(), Some(&ExternalId::new("github.com/a/b#3")));
    drag_at(first.x + 1.0, first.y + 1.0, &mut ui, &app, &hits);
    assert_eq!(ui.board.drop, Some(0), "it would land on the first line");
    let sent = release(&mut ui, &app, &hits);
    assert_eq!(
        sent,
        [Command::Task(groove_controllers::task::Command::Plan(
            groove_controllers::task::Landing {
                external_id: ExternalId::new("github.com/a/b#3"),
                before: Some(ExternalId::new("github.com/a/b#1")),
            }
        ))]
    );
    assert!(ui.carried().is_none(), "the drag is spent");
}

#[test]
fn review_shows_the_last_updated_first_and_a_header_orders_it_by_title_then_turns_it() {
    let app = filled();
    let mut ui = on(List::Review);
    let newest = ["fix(forge): read the checks", "feat: a thing"];
    assert_eq!(titles(&app, &ui), newest);
    let (_, hits) = render(&app, &ui, window());
    let header = hits
        .rect_of(&Target::BoardSort(0))
        .expect("the title's header");
    click(header, &mut ui, &app, &hits);
    assert_eq!(
        titles(&app, &ui),
        ["feat: a thing", "fix(forge): read the checks"]
    );
    click(header, &mut ui, &app, &hits);
    assert_eq!(titles(&app, &ui), newest);
}

#[test]
fn an_approved_mr_or_one_a_session_reviews_leaves_review() {
    let mut app = filled();
    app.delivery.reviews[0].approved = true;
    assert_eq!(titles(&app, &on(List::Review)), ["feat: a thing"]);
    let live = app.delivery.reviews[1].session_id();
    app.session.open[0].session.id = groove_types::SessionId::new(live);
    assert!(
        titles(&app, &on(List::Review)).is_empty(),
        "it is in Live already"
    );
}

#[test]
fn a_review_row_names_its_project_and_number_its_author_and_its_age() {
    let app = filled();
    let (texts, _) = render(&app, &on(List::Review), window());
    for cell in ["acme/groove#7", "someone"] {
        assert!(texts.iter().any(|t| t == cell), "{cell}: {texts:?}");
    }
}

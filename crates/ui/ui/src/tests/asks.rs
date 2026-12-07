//! A cluster write the agent waits on, on its session's row.

use groove_controllers::Command;
use groove_gfx::Fonts;
use groove_types::{ApprovalId, SessionId};

use super::agent::{ask, asking, session_ui};
use crate::Ui;
use crate::hit::Target;
use crate::tests::{all_texts, click, window};

/// Every text the frame drew, over every layer.
fn texts(app: &groove_controllers::AppState, ui: &Ui) -> Vec<String> {
    let (frame, _) = crate::view(app, ui, window(), &mut Fonts::embedded());
    all_texts(&frame)
}

fn committing() -> groove_controllers::AppState {
    let mut one = ask("ap-1", "git_commit", "fix: one");
    one.text = "fix: one\n\nthe body of it".into();
    asking(vec![one])
}

#[test]
fn a_row_that_asks_says_what_it_asks_and_offers_no_buttons() {
    let app = committing();
    let ui = session_ui();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let id = ApprovalId::new("ap-1");
    assert_eq!(
        hits.rect_of(&Target::Approve(id)),
        None,
        "no answer on the row"
    );
    assert!(
        texts(&app, &ui).iter().any(|one| one == "asks to commit"),
        "the row says what it asks, whole"
    );
    let height = |app: &groove_controllers::AppState| {
        let (_, hits) = crate::view(app, &ui, window(), &mut Fonts::embedded());
        let row = hits.rect_of(&Target::Session(SessionId::new("a")));
        row.expect("the row").h
    };
    assert_eq!(
        height(&app),
        height(&asking(Vec::new())),
        "no taller for it"
    );
}

#[test]
fn a_click_on_a_row_that_asks_opens_its_session() {
    let app = committing();
    let mut ui = Ui::default();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let row = hits
        .rect_of(&Target::Session(SessionId::new("a")))
        .expect("the row");
    let acted = click(row, &mut ui, &app, &hits);
    let open = groove_controllers::session::Command::Open {
        session: SessionId::new("a"),
    };
    assert_eq!(acted, [Command::Session(open)]);
}

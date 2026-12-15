//! The review draft over someone else's MR: asked of the agent, its verdict picked, its words and
//! findings written again or dropped, then posted as one.

use groove_controllers::Command;
use groove_controllers::delivery::{self, DraftAct};
use groove_gfx::Fonts;
use groove_types::{Finding, MrState, ReviewDraft, ReviewVerdict, SessionId, Timestamp};

use super::super::moded;
use crate::hit::Target;
use crate::tests::overview::delivery::{showing, snapshot};
use crate::tests::{all_texts, click, press, typed, window};
use crate::views::session::mr::MrAct;
use crate::views::session::{Drafted, View};

/// Someone else's MR on the fixture's worktree, a draft on it when `drafted`.
fn reviewing(drafted: bool) -> groove_controllers::AppState {
    let mut read = snapshot(MrState::Open, None);
    read.details.mine = false;
    let mut app = showing(MrState::Open, read);
    let open = app
        .session
        .get_mut(&SessionId::new("a"))
        .expect("the session");
    let worktree = open.worktrees[0].id.clone();
    if drafted {
        let draft = ReviewDraft {
            verdict: ReviewVerdict::RequestChanges,
            says: "The pool change undoes the fix.".into(),
            findings: vec![Finding {
                path: "values.yaml".into(),
                line: 12,
                body: "issue (blocking): keep 64.".into(),
            }],
            written_at: Timestamp::new(0),
        };
        open.drafts.insert(worktree, draft);
    }
    app
}

fn on_mr() -> crate::Ui {
    let mut ui = moded();
    ui.session.view = View::Forge;
    ui
}

fn pressed(app: &groove_controllers::AppState, ui: &mut crate::Ui, act: MrAct) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    let at = hits.rect_of(&Target::MrAct(act.clone()));
    click(
        at.unwrap_or_else(|| panic!("{act:?} is offered")),
        ui,
        app,
        &hits,
    )
}

fn drafted(act: DraftAct) -> Vec<Command> {
    vec![Command::Delivery(delivery::Command::Draft(act))]
}

#[test]
fn someone_else_s_mr_asks_the_agent_for_a_review_until_one_is_drafted() {
    let (app, mut ui) = (reviewing(false), on_mr());
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(all_texts(&frame).iter().any(|one| one == "YOUR REVIEW"));
    let sent = pressed(&app, &mut ui, MrAct::Review);
    let asked = matches!(sent.as_slice(), [Command::Agent(groove_controllers::agent::Command::SendSkill { id, .. })] if id == "groove:co-review");
    assert!(asked, "{sent:?}");
}

#[test]
fn the_draft_s_verdict_words_and_findings_are_the_user_s_to_change_then_post() {
    let (app, mut ui) = (reviewing(true), on_mr());
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    for said in [
        "REQUEST CHANGES",
        "SAYS",
        "FINDINGS · 1",
        "issue (blocking)",
        "values.yaml:12",
        "keep 64.",
        "post the review",
    ] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    let approve = pressed(&app, &mut ui, MrAct::Verdict(ReviewVerdict::Approve));
    assert_eq!(approve, drafted(DraftAct::Verdict(ReviewVerdict::Approve)));
    assert_eq!(
        pressed(&app, &mut ui, MrAct::DropFinding(0)),
        drafted(DraftAct::Drop(0))
    );
    assert_eq!(pressed(&app, &mut ui, MrAct::Post), drafted(DraftAct::Post));

    pressed(&app, &mut ui, MrAct::Redraft(Drafted::Says));
    let draft = ui.session.noting.as_ref().expect("the box");
    assert_eq!(draft.buffer.text(), "The pool change undoes the fix.");
    typed(" Keep 64.", &mut ui, &app);
    let sent = press(crate::input::Key::Enter, Default::default(), &mut ui, &app);
    let says = "The pool change undoes the fix. Keep 64.".to_string();
    assert_eq!(sent, drafted(DraftAct::Says(says)));
}

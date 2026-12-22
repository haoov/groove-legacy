//! The MR tab's buttons: a thread shown, answered, resolved or deleted, a fix sent aimed at
//! this MR or its pipeline.

use groove_controllers::Command;
use groove_controllers::delivery::{self, ThreadAct};
use groove_gfx::Fonts;
use groove_types::{CiState, MrState, NotePosition};

use super::super::moded;
use crate::hit::Target;
use crate::tests::overview::delivery::{showing, snapshot};
use crate::tests::{click, press, typed, window};
use crate::views::session::View;
use crate::views::session::mr::MrAct;

/// The user's own MR, its pipeline failed, its first thread theirs and on a line.
pub(in crate::tests::modes) fn owned() -> groove_controllers::AppState {
    let mut read = snapshot(MrState::Open, Some(CiState::Failed));
    read.details.mine = true;
    if let Some(ci) = read.ci.as_mut() {
        ci.url = "https://ci.example.com/pipelines/8812".into();
    }
    let first = &mut read.threads[0].notes[0];
    first.mine = true;
    first.position = Some(NotePosition {
        new_path: Some("src/lib.rs".into()),
        new_line: Some(12),
        ..NotePosition::default()
    });
    let mut reply = first.clone();
    (reply.id, reply.body) = ("n2".into(), "fixed in the last push".into());
    read.threads[0].notes.push(reply);
    showing(MrState::Open, read)
}

pub(in crate::tests::modes) fn on_mr() -> crate::Ui {
    let mut ui = moded();
    ui.session.view = View::Forge;
    ui
}

/// The click on `act`'s button, and what it asked.
fn pressed(app: &groove_controllers::AppState, ui: &mut crate::Ui, act: MrAct) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    let target = Target::MrAct(act.clone());
    let at = hits
        .rect_of(&target)
        .unwrap_or_else(|| panic!("{act:?} is offered"));
    click(at, ui, app, &hits)
}

#[test]
fn a_thread_offers_show_reply_resolve_and_delete_on_one_s_own() {
    let (app, ui) = (owned(), on_mr());
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let offered = |act: MrAct| hits.rect_of(&Target::MrAct(act)).is_some();
    assert!(offered(MrAct::Show("t1".into())));
    assert!(offered(MrAct::Reply("t1".into())));
    assert!(offered(MrAct::Resolve("t1".into(), true)));
    assert!(offered(MrAct::Delete("n1".into())));
    assert!(
        offered(MrAct::Edit("t1".into(), "n1".into())),
        "the first note"
    );
    assert!(offered(MrAct::Edit("t1".into(), "n2".into())), "the reply");
    assert!(offered(MrAct::Delete("n2".into())));
    assert!(!offered(MrAct::Show("t2".into())), "t2 stands on no line");
}

#[test]
fn show_opens_the_thread_s_line_on_diff_against_its_base() {
    let (app, mut ui) = (owned(), on_mr());
    let sent = pressed(&app, &mut ui, MrAct::Show("t1".into()));
    let base = groove_controllers::workspace::Command::SetMode {
        mode: groove_types::DiffMode::Base,
    };
    assert_eq!(sent.first(), Some(&Command::Workspace(base)), "{sent:?}");
    assert_eq!(ui.session.view, View::Diff);
    assert_eq!(ui.session.revealing, Some(("src/lib.rs".into(), 12)));
}

#[test]
fn a_reply_is_typed_under_its_thread_and_sent_on_enter() {
    let (app, mut ui) = (owned(), on_mr());
    pressed(&app, &mut ui, MrAct::Reply("t1".into()));
    typed("done", &mut ui, &app);
    let sent = press(crate::input::Key::Enter, Default::default(), &mut ui, &app);
    let reply = ThreadAct::Reply {
        thread: "t1".into(),
        body: "done".into(),
    };
    assert_eq!(sent, [Command::Delivery(delivery::Command::Thread(reply))]);
    assert!(ui.session.noting.is_none(), "the box closes");
}

#[test]
fn the_reply_takes_a_paste_without_its_carriage_returns() {
    let (app, mut ui) = (owned(), on_mr());
    pressed(&app, &mut ui, MrAct::Reply("t1".into()));
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let paste = crate::input::Input::Paste("  one\r\n  two\r\n".into());
    crate::input::handle(paste, &mut ui, &app, &hits, window());
    let typed = ui
        .session
        .noting
        .as_ref()
        .map(|one| one.input.text().to_string());
    assert_eq!(typed.as_deref(), Some("  one\n  two\n"));
}

#[test]
fn resolve_and_delete_ask_the_forge() {
    let (app, mut ui) = (owned(), on_mr());
    let resolve = ThreadAct::Resolve {
        thread: "t1".into(),
        resolve: true,
    };
    let sent = pressed(&app, &mut ui, MrAct::Resolve("t1".into(), true));
    assert_eq!(
        sent,
        [Command::Delivery(delivery::Command::Thread(resolve))]
    );
    let delete = ThreadAct::Delete { note: "n1".into() };
    let sent = pressed(&app, &mut ui, MrAct::Delete("n1".into()));
    assert_eq!(sent, [Command::Delivery(delivery::Command::Thread(delete))]);
}

#[test]
fn fix_sends_fix_notes_at_the_mr_and_fix_ci_at_its_failed_pipeline() {
    let (app, mut ui) = (owned(), on_mr());
    let skill = |sent: &[Command]| match sent {
        [Command::Agent(groove_controllers::agent::Command::SendSkill { id, args, .. })] => {
            (id.clone(), args.clone())
        }
        other => panic!("{other:?}"),
    };
    let notes = pressed(&app, &mut ui, MrAct::FixNotes);
    let url = "https://github.com/acme/groove/pull/7".to_string();
    assert_eq!(skill(&notes), ("groove:fix-notes".into(), Some(url)));
    let ci = pressed(&app, &mut ui, MrAct::FixCi);
    let url = "https://ci.example.com/pipelines/8812".to_string();
    assert_eq!(skill(&ci), ("groove:fix-ci".into(), Some(url)));
}

#[test]
fn someone_else_s_mr_offers_no_fix() {
    let mut read = snapshot(MrState::Open, Some(CiState::Failed));
    read.details.mine = false;
    let (app, ui) = (showing(MrState::Open, read), on_mr());
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    for act in [MrAct::FixNotes, MrAct::FixCi] {
        assert!(hits.rect_of(&Target::MrAct(act)).is_none());
    }
}

#[test]
fn one_s_own_reply_is_written_again_in_its_place() {
    let (app, mut ui) = (owned(), on_mr());
    pressed(&app, &mut ui, MrAct::Edit("t1".into(), "n2".into()));
    let draft = ui.session.noting.as_ref().expect("the box");
    assert_eq!(draft.input.text(), "fixed in the last push");
    typed(" today", &mut ui, &app);
    let sent = press(crate::input::Key::Enter, Default::default(), &mut ui, &app);
    let edit = ThreadAct::Edit {
        note: "n2".into(),
        body: "fixed in the last push today".into(),
    };
    assert_eq!(sent, [Command::Delivery(delivery::Command::Thread(edit))]);
}

/// A key on FORGE, against what the last frame drew.
fn key(c: char, ui: &mut crate::Ui, app: &groove_controllers::AppState) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    crate::input::handle(crate::tests::typed_key(c), ui, app, &hits, window())
}

#[test]
fn forge_holds_a_row_and_its_thread_answers_its_keys() {
    let (app, mut ui) = (owned(), on_mr());
    ui.focus = crate::Focus::Middle;
    assert_eq!(ui.region(&app), crate::Region::Forge);
    key('g', &mut ui, &app);
    key('g', &mut ui, &app);
    let rule = crate::grid::key_of(crate::views::session::mr::MR);
    assert_eq!(
        ui.session.forge.place.held,
        Some((rule, 0, 0)),
        "the MR's rule"
    );
    let mut sent = Vec::new();
    for _ in 0..40 {
        if !sent.is_empty() {
            break;
        }
        key('j', &mut ui, &app);
        key(',', &mut ui, &app);
        sent = key('x', &mut ui, &app);
    }
    let resolve = ThreadAct::Resolve {
        thread: "t1".into(),
        resolve: true,
    };
    assert_eq!(
        sent,
        [Command::Delivery(delivery::Command::Thread(resolve))]
    );
    key(',', &mut ui, &app);
    key('r', &mut ui, &app);
    let noting = ui.session.noting.as_ref().expect("the reply box");
    assert_eq!(noting.thread, "t1");
}

#[test]
fn tab_on_the_activity_rule_or_a_row_under_it_shows_its_next_filter() {
    use crate::views::session::mr::{ForgePane, Shown};
    let (app, mut ui) = (owned(), on_mr());
    ui.focus = crate::Focus::Middle;
    key('g', &mut ui, &app);
    key('g', &mut ui, &app);
    for _ in 0..40 {
        if crate::tests::held_words::<ForgePane>(&app, &ui).starts_with("ACTIVITY") {
            break;
        }
        key('j', &mut ui, &app);
    }
    key('\t', &mut ui, &app);
    assert_eq!(ui.session.activity, Shown::Threads);
    key('\t', &mut ui, &app);
    assert_eq!(ui.session.activity, Shown::Commits);
    key('⇤', &mut ui, &app);
    assert_eq!(ui.session.activity, Shown::Threads);
    key('j', &mut ui, &app);
    key('j', &mut ui, &app);
    key('\t', &mut ui, &app);
    assert_eq!(ui.session.activity, Shown::Commits);
    let held = crate::tests::held_words::<ForgePane>(&app, &ui);
    assert!(held.starts_with("ACTIVITY"), "{held}");
}

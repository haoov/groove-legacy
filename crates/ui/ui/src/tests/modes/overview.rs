//! The Overview tab in the modes layout: each repo apart on its card, the sidebar on the
//! session's kind.

use groove_gfx::Fonts;

use super::moded;
use crate::hit::Target;
use crate::tests::chat::talking;
use crate::tests::{all_texts, window};
use crate::views::session::Mode;

fn overview() -> crate::Ui {
    let mut ui = moded();
    ui.session.mode = Mode::Overview;
    ui
}

#[test]
fn the_overview_shows_each_repo_apart_with_its_worktree_in_a_row() {
    let app = talking(Vec::new());
    let ui = overview();
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    for said in [
        "REPOS · 1",
        "kiwi",
        "gitlab.example.com/g/kiwi",
        "explorer/alpha",
    ] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    let worktree = Target::Worktree(groove_types::WorktreeId::new("wt-1"));
    assert!(hits.rect_of(&worktree).is_some(), "its row selects it");
    assert!(!texts.iter().any(|one| one.contains("comes to this layout")));
}

#[test]
fn the_overview_s_sidebar_heads_on_the_session_s_kind_and_folds() {
    let app = talking(Vec::new());
    let mut ui = overview();
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(all_texts(&frame).iter().any(|one| one == "EXPLORER"));
    let head = hits
        .rect_of(&Target::AsideFold)
        .expect("the sidebar's head");
    crate::tests::click(head, &mut ui, &app, &hits);
    assert!(ui.session.folded);
}

#[test]
fn a_card_s_head_folds_the_card_on_the_overview() {
    let app = talking(Vec::new());
    let mut ui = overview();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let repo = app.session.selected().expect("a session").repos[0]
        .id
        .as_str()
        .to_string();
    let head = hits
        .rect_of(&Target::CardFold(repo))
        .expect("the repo's head");
    crate::tests::click(head, &mut ui, &app, &hits);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let worktree = Target::Worktree(groove_types::WorktreeId::new("wt-1"));
    assert!(
        hits.rect_of(&worktree).is_none(),
        "its worktree rows fold away"
    );
}

fn resume(summary: &str, done: &[&str]) -> groove_types::Resume {
    groove_types::Resume {
        summary: summary.into(),
        done: done.iter().map(|one| one.to_string()).collect(),
        needs_you: vec!["Alex asks why 0.10 on !44".into()],
        next: vec!["port the Kubernetes tab".into()],
        written_at: groove_types::Timestamp::now(),
        turns: Some(41),
    }
}

fn resumed(app: &mut groove_controllers::AppState, one: groove_types::Resume) {
    let open = app.session.selected.clone().expect("a session");
    app.session.get_mut(&open).expect("open").resume = Some(one);
}

#[test]
fn the_resume_card_stands_with_no_resume_and_its_button_asks_the_agent() {
    let app = talking(Vec::new());
    let mut ui = overview();
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(texts.iter().any(|one| one.contains("asks the agent where")));
    let id = app.session.selected.clone().expect("a session");
    let button = hits
        .rect_of(&Target::Resume(id.clone()))
        .expect("its button");
    let sent = crate::tests::click(button, &mut ui, &app, &hits);
    let asked = groove_controllers::session::Command::Resume { session: id };
    assert_eq!(sent, [groove_controllers::Command::Session(asked)]);
}

#[test]
fn the_resume_card_shows_the_summary_and_each_section_and_a_new_one_replaces_it() {
    let mut app = talking(Vec::new());
    resumed(&mut app, resume("The dock is done.", &["the dock"]));
    let ui = overview();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    for said in [
        "The dock is done.",
        "DONE · 1",
        "the dock",
        "NEEDS YOU · 1",
        "Alex asks why 0.10 on !44",
        "NEXT · 1",
        "port the Kubernetes tab",
    ] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    assert!(texts.iter().any(|one| one.contains("from 41 turns")));

    resumed(&mut app, resume("All of it is pushed.", &["the prompt"]));
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(texts.iter().any(|one| one == "All of it is pushed."));
    assert!(texts.iter().any(|one| one == "the prompt"));
    assert!(!texts.iter().any(|one| one == "The dock is done."));
    assert!(!texts.iter().any(|one| one == "the dock"));
}

#[test]
fn a_long_item_wraps_in_its_column_and_every_word_shows() {
    let long = "the board panel with its tables, row menus, background starts and the attention logic gone";
    let mut app = talking(Vec::new());
    resumed(&mut app, resume("Pushed.", &[long]));
    let ui = overview();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(
        !texts.iter().any(|one| one == long),
        "wrapped on more than one line"
    );
    assert!(
        !texts.iter().any(|one| one.contains('…')),
        "nothing cut: {texts:?}"
    );
    let drawn: String = texts
        .iter()
        .filter(|one| long.contains(one.trim()))
        .map(|one| one.trim())
        .collect::<Vec<_>>()
        .join(" ");
    assert_eq!(drawn, long, "every word shows, in order");
}

#[test]
fn the_resume_card_folds_on_its_head_and_keeps_its_button() {
    let mut app = talking(Vec::new());
    resumed(&mut app, resume("The dock is done.", &["the dock"]));
    let mut ui = overview();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let head = hits
        .rect_of(&Target::CardFold("resume".into()))
        .expect("the card's head");
    crate::tests::click(head, &mut ui, &app, &hits);
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        !all_texts(&frame)
            .iter()
            .any(|one| one == "The dock is done.")
    );
    let id = app.session.selected.clone().expect("a session");
    assert!(hits.rect_of(&Target::Resume(id)).is_some());
}

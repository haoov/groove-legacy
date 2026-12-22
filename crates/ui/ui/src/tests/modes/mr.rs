//! The MR tab: shown while the selected worktree has an MR, its card and activity, its facts and pipeline.

pub(super) mod acts;
mod pipeline;
mod review;

use groove_gfx::Fonts;
use groove_types::{CiState, Happened, MrEvent, MrState, Pushed, ReviewState, Timestamp};

use super::moded;
use crate::hit::Target;
use crate::tests::overview::delivery::{showing, snapshot};
use crate::tests::{all_texts, full_app, window};
use crate::views::session::View;

fn reviewed() -> groove_controllers::AppState {
    let mut read = snapshot(MrState::Open, Some(CiState::Failed));
    read.details.description = "Reads the checks off the head commit.".into();
    if let Some(ci) = read.ci.as_mut() {
        ci.url = "https://gitlab.example.com/g/kiwi/-/pipelines/8812".into();
        ci.finished_at = Some(Timestamp::new(30));
    }
    let event = |at, who: &str, what| MrEvent {
        at: Timestamp::new(at),
        who: who.into(),
        what,
    };
    let pushed = Pushed {
        sha: "1a2b3c4".into(),
        subject: "feat: read the checks".into(),
    };
    read.events = vec![
        event(10, "alice", Happened::Pushed(vec![pushed])),
        event(20, "bob", Happened::Reviewed(ReviewState::Approved)),
        event(25, "alice", Happened::Rebased("main".into())),
    ];
    showing(MrState::Open, read)
}

#[test]
fn forge_stands_in_change_and_with_no_mr_asks_the_agent_to_open_one() {
    let mut ui = moded();
    ui.session.view = View::Forge;
    let bare = full_app();
    let (frame, hits) = crate::view(&bare, &ui, window(), &mut Fonts::embedded());
    let texts = crate::tests::all_texts(&frame);
    assert!(
        texts.iter().any(|one| one == "No MR on this branch yet."),
        "{texts:?}"
    );
    assert!(
        hits.rect_of(&Target::ViewTab(View::Forge)).is_some(),
        "FORGE in Change's strip"
    );
    let ask = Target::MrAct(crate::views::session::mr::MrAct::Create);
    let button = hits.rect_of(&ask).expect("the ask");
    let asked = crate::tests::click(button, &mut ui, &bare, &hits);
    assert!(
        matches!(
            asked.as_slice(),
            [groove_controllers::Command::Agent(
                groove_controllers::agent::Command::Say { .. }
            )]
        ),
        "{asked:?}"
    );

    let app = reviewed();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = crate::tests::all_texts(&frame);
    assert!(!texts.iter().any(|one| one == "No MR on this branch yet."));
}

#[test]
fn with_no_mr_enter_on_its_row_asks_the_agent_to_open_one() {
    let mut ui = moded();
    (ui.session.view, ui.focus) = (View::Forge, crate::Focus::Middle);
    let bare = full_app();
    let metrics = window();
    let mut asked = Vec::new();
    for key in [crate::input::Key::Char('j'), crate::input::Key::Enter] {
        let (_, hits) = crate::view(&bare, &ui, metrics, &mut Fonts::embedded());
        let pressed = crate::input::Input::Key {
            key,
            mods: Default::default(),
        };
        asked = crate::input::handle(pressed, &mut ui, &bare, &hits, metrics);
    }
    let said = matches!(
        asked.as_slice(),
        [groove_controllers::Command::Agent(
            groove_controllers::agent::Command::Say { .. }
        )]
    );
    assert!(said, "{asked:?}");
}

#[test]
fn the_mr_tab_holds_its_card_its_activity_its_facts_and_its_pipeline() {
    let app = reviewed();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let page = Target::MrPage("https://github.com/acme/groove/pull/7".into());
    let link = hits.rect_of(&page).expect("the MR's number in the sidebar");
    let sidebar = crate::layout::Layout::of(window(), &ui).sidebar;
    assert!(sidebar.contains(link.x, link.y), "{link:?} in {sidebar:?}");
    let texts = all_texts(&frame);
    for said in [
        "Reads the checks off the head commit.",
        "ACTIVITY",
        "THREADS · 2",
        "rebased on",
        "main",
        "pushed 1 commit",
        "1a2b3c4",
        "feat: read the checks",
        "approved",
        "#7",
        "PIPELINE · #8812",
        "failed",
    ] {
        assert!(
            texts.iter().any(|one| one.trim() == said),
            "{said}: {texts:?}"
        );
    }
}

#[test]
fn the_activity_runs_oldest_first_whatever_each_item_is() {
    let app = reviewed();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    let place = |said: &str| texts.iter().position(|one| one.trim() == said);
    let pushed = place("pushed 1 commit").expect("the push");
    let approved = place("approved").expect("the verdict");
    assert!(pushed < approved, "{texts:?}");
}

#[test]
fn a_chip_keeps_the_threads_or_the_commits_and_all_brings_everything_back() {
    let app = reviewed();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let shown = |ui: &crate::Ui| {
        let (frame, hits) = crate::view(&app, ui, window(), &mut Fonts::embedded());
        (all_texts(&frame), hits)
    };
    let (_, hits) = shown(&ui);
    let commits = Target::ActivityShown(crate::views::session::mr::Shown::Commits);
    crate::tests::click(
        hits.rect_of(&commits).expect("its chip"),
        &mut ui,
        &app,
        &hits,
    );
    let (texts, hits) = shown(&ui);
    assert!(
        texts.iter().any(|one| one.trim() == "pushed 1 commit"),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|one| one.trim() == "rebased on"),
        "{texts:?}"
    );
    assert!(
        !texts.iter().any(|one| one.trim() == "approved"),
        "{texts:?}"
    );

    let threads = Target::ActivityShown(crate::views::session::mr::Shown::Threads);
    crate::tests::click(
        hits.rect_of(&threads).expect("its chip"),
        &mut ui,
        &app,
        &hits,
    );
    let (texts, _) = shown(&ui);
    assert!(
        !texts.iter().any(|one| one.trim() == "pushed 1 commit"),
        "{texts:?}"
    );
    assert!(
        texts.iter().any(|one| one.trim() == "commented"),
        "{texts:?}"
    );
}

#[test]
fn a_pushed_commit_opens_its_change_on_diff() {
    let app = reviewed();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let commit = Target::Commit("1a2b3c4".into());
    let sent = crate::tests::click(
        hits.rect_of(&commit).expect("its row"),
        &mut ui,
        &app,
        &hits,
    );
    assert_eq!(ui.session.view, View::Diff);
    let open = groove_controllers::workspace::Command::OpenCommit {
        sha: "1a2b3c4".into(),
    };
    assert!(
        sent.contains(&groove_controllers::Command::Workspace(open)),
        "{sent:?}"
    );
}

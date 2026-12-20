//! What the row, the header and the overview show of a worktree's merge request.

use groove_controllers::AppState;
use groove_controllers::delivery_service::{Delivered, Snapshot};
use groove_types::{
    CiState, CiStatus, Forge, Mr, MrApproval, MrDetails, MrId, MrNote, MrState, MrThread,
    ReviewState, Reviewer, SessionId, Timestamp, WorktreeId,
};

use crate::tests::{full_app, metrics};
use crate::view;
use groove_ui_kit::base::style::{Role, Styles};
use groove_ui_kit::base::tokens::Tokens;

/// The MR row the database holds, in this state.
fn mr(worktree: &WorktreeId, state: MrState) -> Mr {
    Mr {
        id: MrId::new("m1"),
        worktree: worktree.clone(),
        forge: Forge::Github,
        remote_id: "7".into(),
        url: "https://github.com/acme/groove/pull/7".into(),
        state,
    }
}

/// A read of the MR in this state: its run, no reviewer yet, two threads nobody resolved.
pub(crate) fn snapshot(state: MrState, ci: Option<CiState>) -> Snapshot {
    let mut read = read();
    read.details.state = state;
    read.details.approval = None;
    read.details.reviewers = Vec::new();
    read.ci = ci.map(|state| CiStatus {
        state,
        url: String::new(),
        finished_at: None,
        stages: Vec::new(),
    });
    read.threads = vec![thread("t1"), thread("t2")];
    read
}

fn thread(id: &str) -> MrThread {
    MrThread {
        id: id.into(),
        notes: vec![MrNote {
            id: "n1".into(),
            mine: false,
            author: "reviewer".into(),
            body: "issue: this drops the error".into(),
            created_at: Timestamp::new(0),
            resolved: false,
            resolvable: true,
            position: None,
        }],
    }
}

/// The fixture's worktree, its MR read as the poll leaves it.
pub(crate) fn showing(state: MrState, read: Snapshot) -> AppState {
    let mut app = full_app();
    let worktree = app
        .session
        .get(&SessionId::new("a"))
        .expect("the fixture's session")
        .worktrees[0]
        .id
        .clone();
    let mr = mr(&worktree, state);
    let now = groove_types::Timestamp::now();
    app.delivery.took(
        &worktree,
        Delivered {
            mr,
            read,
            unassigned: None,
        },
        now,
    );
    app
}

fn open_with(ci: Option<CiState>) -> AppState {
    showing(MrState::Open, snapshot(MrState::Open, ci))
}

fn drawn(app: &AppState) -> Vec<String> {
    let (frame, _) = view(
        app,
        &super::overviewed(),
        metrics(1280, 800, 1.0),
        &mut groove_gfx::Fonts::embedded(),
    );
    let layers = frame.layers().iter();
    layers
        .flat_map(|layer| layer.texts.iter().map(|t| t.text.clone()))
        .collect()
}

#[test]
fn an_open_mr_shows_its_number_and_its_notes() {
    let app = open_with(None);
    let texts = drawn(&app);
    assert!(texts.iter().any(|t| t == "#7"), "{texts:?}");
    let (frame, _) = view(
        &app,
        &super::overviewed(),
        metrics(1280, 800, 1.0),
        &mut groove_gfx::Fonts::embedded(),
    );
    let icons = frame.layers().iter().flat_map(|layer| layer.icons.iter());
    let note = groove_ui_kit::base::mark::Mark::Note.shape();
    assert!(
        icons.into_iter().any(|one| one.icon == note),
        "the notes mark"
    );
    assert!(texts.iter().any(|t| t == "2"), "two notes: {texts:?}");
}

/// The colour `word` is drawn in, where it is drawn.
fn colour_of(app: &AppState, word: &str) -> Option<groove_gfx::Color> {
    let (frame, _) = view(
        app,
        &super::overviewed(),
        metrics(1280, 800, 1.0),
        &mut groove_gfx::Fonts::embedded(),
    );
    let texts = &frame.layers()[0].texts;
    texts.iter().find(|t| t.text == word).map(|t| t.style.color)
}

fn role(app: &AppState, role: Role) -> Option<groove_gfx::Color> {
    let styles = Styles::new(app.config.theme(), Tokens::new(1.0));
    Some(styles.color(role))
}

#[test]
fn ci_is_a_word_in_the_colour_of_its_run() {
    for (ci, wanted) in [
        (CiState::Failed, Role::Bad),
        (CiState::Success, Role::Ok),
        (CiState::Running, Role::Attention),
        (CiState::Canceled, Role::Ghost),
    ] {
        let app = open_with(Some(ci));
        assert_eq!(colour_of(&app, "ci"), role(&app, wanted), "{ci:?}");
    }
}

#[test]
fn a_merged_mr_says_merged_in_purple_in_place_of_its_review_and_its_run() {
    let app = showing(
        MrState::Merged,
        snapshot(MrState::Merged, Some(CiState::Success)),
    );
    assert_eq!(colour_of(&app, "merged"), role(&app, Role::Merged));
    assert!(colour_of(&app, "ci").is_none());
}

#[test]
fn a_worktree_with_no_mr_draws_nothing_of_one() {
    let texts = drawn(&full_app());
    assert!(!texts.iter().any(|t| t.starts_with('#')), "{texts:?}");
    assert!(!texts.iter().any(|t| t.contains('✎')));
}

/// The fixture's MR with one reviewer standing at `state`, approved when it says so.
fn reviewed(state: ReviewState, approved: bool) -> AppState {
    let mut read = snapshot(MrState::Open, None);
    read.details.reviewers = vec![Reviewer {
        name: "reviewer".into(),
        state,
    }];
    read.details.approval = Some(MrApproval {
        approved,
        approved_by_me: false,
        approved_by: Vec::new(),
    });
    showing(MrState::Open, read)
}

#[test]
fn what_the_reviewers_said_is_a_word_beside_the_number() {
    for (state, approved, word, wanted) in [
        (ReviewState::Approved, true, "approved", Role::Ok),
        (ReviewState::Commented, false, "comments", Role::Attention),
        (ReviewState::ChangesRequested, false, "changes", Role::Bad),
        (ReviewState::Requested, false, "review", Role::Attention),
    ] {
        let app = reviewed(state, approved);
        assert_eq!(colour_of(&app, word), role(&app, wanted), "{state:?}");
    }
}

#[test]
fn comments_left_outweigh_an_approval() {
    let app = reviewed(ReviewState::Commented, true);
    assert!(colour_of(&app, "comments").is_some());
    assert!(colour_of(&app, "approved").is_none());
}

/// A read of the MR, as the poll leaves it in the slice.
fn read() -> Snapshot {
    Snapshot {
        head: "cafe1234".into(),
        node: "PR_node".into(),
        number: "7".into(),
        details: MrDetails {
            mine: true,
            title: "fix(forge): read the checks".into(),
            description: String::new(),
            author: "haoov".into(),
            source_branch: "explorer/alpha".into(),
            target_branch: "main".into(),
            state: MrState::Open,
            draft: false,
            created_at: Timestamp::new(0),
            updated_at: Timestamp::new(0),
            web_url: "https://github.com/acme/groove/pull/7".into(),
            approval: Some(MrApproval {
                approved: true,
                approved_by_me: false,
                approved_by: vec!["reviewer".into()],
            }),
            reviewers: vec![Reviewer {
                name: "reviewer".into(),
                state: ReviewState::Approved,
            }],
        },
        ci: Some(CiStatus {
            state: CiState::Failed,
            url: "https://github.com/acme/groove/runs/2".into(),
            finished_at: None,
            stages: Vec::new(),
        }),
        events: Vec::new(),
        revision: groove_types::Revision::next(),
        threads: vec![MrThread {
            id: "THREAD_1".into(),
            notes: vec![MrNote {
                id: "n1".into(),
                mine: false,
                author: "reviewer".into(),
                body: "issue: this drops the error".into(),
                created_at: Timestamp::new(0),
                resolved: false,
                resolvable: true,
                position: None,
            }],
        }],
    }
}

#[test]
fn a_comment_nobody_can_resolve_is_not_an_open_note() {
    let mut read = snapshot(MrState::Open, None);
    read.threads[1].notes[0].resolvable = false;
    let texts = drawn(&showing(MrState::Open, read));
    assert!(texts.iter().any(|t| t == "1"), "one open note: {texts:?}");
    assert!(!texts.iter().any(|t| t == "2"), "{texts:?}");
}

#[test]
fn the_mr_stands_after_the_branch_and_opens_its_page() {
    let app = open_with(None);
    let mut ui = super::overviewed();
    let window = metrics(1280, 800, 1.0);
    let (_, hits) = view(&app, &ui, window, &mut groove_gfx::Fonts::embedded());
    let (frame, _) = view(&app, &ui, window, &mut groove_gfx::Fonts::embedded());
    let info = crate::layout::Layout::of(window, &ui).agent;
    let mut branches = frame.layers()[0].texts.iter();
    let branch = branches
        .find(|run| run.text == "explorer/alpha" && info.contains(run.x, run.y + 1.0))
        .expect("the branch");
    let url = "https://github.com/acme/groove/pull/7".to_string();
    let link = hits
        .rect_of(&crate::hit::Target::MrPage(url.clone()))
        .expect("the MR's number");
    assert!(link.x > branch.x, "{link:?} after {branch:?}");

    let commands = crate::input::handle(
        crate::input::Input::Press {
            x: link.x + link.w / 2.0,
            y: link.y + link.h / 2.0,
            mods: Default::default(),
        },
        &mut ui,
        &app,
        &hits,
        window,
    );
    let browse = groove_controllers::delivery::Command::BrowseMr { url };
    assert_eq!(
        commands,
        vec![groove_controllers::Command::Delivery(browse)]
    );
}

#[test]
fn a_long_branch_is_cut_so_the_row_never_reaches_past_its_area() {
    let mut app = open_with(Some(CiState::Failed));
    let open = app
        .session
        .get_mut(&SessionId::new("a"))
        .expect("the fixture's session");
    open.worktrees[0].branch = "explorer/".to_string() + &"a-very-long-name-".repeat(12);
    let window = metrics(1280, 800, 1.0);
    let (frame, _) = view(
        &app,
        &super::overviewed(),
        window,
        &mut groove_gfx::Fonts::embedded(),
    );
    let workspace = crate::layout::Layout::of(window, &super::overviewed()).agent;
    let layer = &frame.layers()[0];
    let over = layer
        .texts
        .iter()
        .filter(|t| t.x >= workspace.right())
        .count();
    assert_eq!(over, 0, "every run starts inside the tab");
    let icons = layer
        .icons
        .iter()
        .filter(|i| i.rect.right() > workspace.right())
        .count();
    assert_eq!(icons, 0, "so does every mark");
}

/// The view and commands `key` gives on the last worktree row, walked up from the foot.
fn entered(
    app: &AppState,
    keys: &[crate::input::Key],
) -> (
    crate::views::session::View,
    Vec<groove_controllers::Command>,
) {
    let mut ui = super::overviewed();
    ui.focus = crate::Focus::Middle;
    let window = metrics(1280, 800, 1.0);
    let press = |key, ui: &mut crate::Ui| {
        let (_, hits) = view(app, ui, window, &mut groove_gfx::Fonts::embedded());
        let input = crate::input::Input::Key {
            key,
            mods: Default::default(),
        };
        crate::input::handle(input, ui, app, &hits, window)
    };
    press(crate::input::Key::Char('G'), &mut ui);
    for _ in 0..3 {
        let sent: Vec<_> = keys.iter().flat_map(|key| press(*key, &mut ui)).collect();
        if ui.session.view != crate::views::session::View::Overview || sent.iter().any(selects) {
            return (ui.session.view, sent);
        }
        press(crate::input::Key::Char('k'), &mut ui);
    }
    (ui.session.view, Vec::new())
}

#[test]
fn o_on_a_worktree_opens_forge_with_an_mr_and_diff_without() {
    use crate::input::Key;
    use crate::views::session::View;
    let app = open_with(None);
    let (view, sent) = entered(&app, &[Key::Char(','), Key::Char('o')]);
    assert_eq!(view, View::Forge);
    assert!(sent.iter().any(selects), "{sent:?}");
    assert_eq!(
        entered(&full_app(), &[Key::Char(','), Key::Char('o')]).0,
        View::Diff
    );
}

#[test]
fn enter_on_a_worktree_selects_it_and_stays_on_the_overview() {
    let (view, sent) = entered(&open_with(None), &[crate::input::Key::Enter]);
    assert!(sent.iter().any(selects), "{sent:?}");
    assert_eq!(view, crate::views::session::View::Overview);
}

fn selects(one: &groove_controllers::Command) -> bool {
    matches!(
        one,
        groove_controllers::Command::Session(
            groove_controllers::session::Command::SelectWorktree { .. }
        )
    )
}

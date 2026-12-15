//! The rail's FEED tab: what it says and where a line leads.

use groove_gfx::Fonts;
use groove_types::{SessionId, TimelineEvent, TimelineKind, Timestamp};

use crate::hit::Target;
use crate::tests::{app, click, window};
use crate::{Ui, view};

mod look;

fn line(session: &str, at: i64, kind: TimelineKind, subject: &str) -> TimelineEvent {
    TimelineEvent {
        session: SessionId::new(session),
        at: Timestamp::new(at),
        kind,
        subject: subject.to_string(),
        payload: serde_json::Value::Null,
    }
}

/// The fixture's two sessions, with a line each.
pub(super) fn fed() -> groove_controllers::AppState {
    let mut app = app();
    app.session.feed = vec![
        line("b", 20, TimelineKind::Push, "fix/two"),
        line("a", 10, TimelineKind::Commit, "fix: one"),
    ];
    app
}

/// The rail on its FEED tab.
pub(super) fn on_feed() -> Ui {
    let mut ui = Ui::default();
    ui.rail.feeding = true;
    ui
}

/// The rail wide enough for a whole line of the log; at its default width long lines are cut.
fn wide(ui: &Ui) -> Ui {
    let mut ui = ui.clone();
    ui.split.rail = 420.0;
    ui
}

/// Every text the rail drew, the rail wide.
fn in_rail(app: &groove_controllers::AppState, ui: &Ui) -> Vec<String> {
    let ui = &wide(ui);
    let (frame, _) = view(app, ui, window(), &mut Fonts::embedded());
    let rail = crate::layout::Layout::of(window(), ui).rail;
    frame.layers()[0]
        .texts
        .iter()
        .filter(|run| run.x < rail.right())
        .map(|run| run.text.clone())
        .collect()
}

#[test]
fn the_feed_says_what_each_session_did() {
    let drawn = in_rail(&fed(), &on_feed());
    assert!(drawn.iter().any(|one| one == "FEED"), "{drawn:?}");
    for one in ["a \u{b7} commit fix: one", "b \u{b7} push fix/two", "git"] {
        assert!(drawn.iter().any(|drawn| drawn == one), "{one}: {drawn:?}");
    }
}

#[test]
fn a_feed_with_nothing_in_it_says_so() {
    let drawn = in_rail(&app(), &on_feed());
    assert!(drawn.iter().any(|one| one == "nothing yet"), "{drawn:?}");
}

#[test]
fn a_job_in_flight_stands_at_the_top_of_the_feed() {
    let mut app = fed();
    app.begin("committing");
    let drawn = in_rail(&app, &on_feed());
    let job = drawn.iter().position(|one| one == "committing");
    let done = drawn.iter().position(|one| one == "b \u{b7} push fix/two");
    assert!(job.is_some(), "{drawn:?}");
    assert!(drawn.iter().any(|one| one == "job"), "its code: {drawn:?}");
    assert!(job < done, "what runs stands above what is over: {drawn:?}");
}

#[test]
fn an_error_is_a_line_of_the_feed() {
    let mut app = fed();
    app.failed(groove_types::Error::internal("no such branch"));
    let drawn = in_rail(&app, &on_feed());
    let bad = drawn.iter().position(|one| one == "no such branch");
    let old = drawn.iter().position(|one| one == "b \u{b7} push fix/two");
    assert!(bad.is_some(), "{drawn:?}");
    assert!(drawn.iter().any(|one| one == "err"), "{drawn:?}");
    assert!(bad < old, "the newest first: {drawn:?}");
}

#[test]
fn an_error_is_drawn_in_the_colour_of_a_failure() {
    let mut app = fed();
    app.failed(groove_types::Error::internal("no such branch"));
    let (frame, _) = view(&app, &on_feed(), window(), &mut Fonts::embedded());
    let tokens = crate::Tokens::new(1.0);
    let styles =
        groove_ui_kit::base::style::Styles::new(groove_types::ThemeName::default(), tokens);
    for text in ["err", "no such branch"] {
        let bad = frame.layers()[0].texts.iter().find(|run| run.text == text);
        let bad = bad.expect("the error");
        assert_eq!(
            bad.style.color,
            styles.color(groove_ui_kit::base::style::Role::Bad),
            "{text}"
        );
    }
}

#[test]
fn what_a_job_says_is_a_line_of_the_feed() {
    let mut app = fed();
    app.say("main is behind origin");
    let drawn = in_rail(&app, &on_feed());
    assert!(
        drawn.iter().any(|one| one == "main is behind origin"),
        "{drawn:?}"
    );
}

#[test]
fn a_job_and_an_error_are_said_in_the_feed_and_nowhere_else() {
    let mut app = fed();
    app.begin("committing");
    app.failed(groove_types::Error::internal("no such branch"));
    let ui = on_feed();
    let (frame, _) = view(&app, &ui, window(), &mut Fonts::embedded());
    let feed = crate::layout::Layout::of(window(), &ui).sessions;
    let body = feed.bottom() - crate::Tokens::new(1.0).bar;
    for text in ["committing", "err", "no such branch"] {
        let drawn: Vec<&groove_gfx::TextRun> = frame.layers()[0]
            .texts
            .iter()
            .filter(|run| run.text == text)
            .collect();
        assert_eq!(drawn.len(), 1, "{text} is drawn once");
        assert!(drawn[0].y < body, "{text} stands in the feed's own body");
    }
}

#[test]
fn a_line_takes_the_user_to_the_session_it_belongs_to() {
    let app = fed();
    let mut ui = on_feed();
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let target = Target::FeedLine(Some(SessionId::new("b")), Timestamp::new(20));
    let line = hits.rect_of(&target).expect("the line");
    let acted = crate::tests::click(line, &mut ui, &app, &hits);
    assert!(
        acted.iter().any(|one| matches!(
            one,
            groove_controllers::Command::Session(
                groove_controllers::session::Command::Open { session }
            ) if session.as_str() == "b"
        )),
        "{acted:?}"
    );
}

#[test]
fn an_error_and_a_job_lead_to_no_session() {
    let mut app = fed();
    app.begin("committing");
    app.failed(groove_types::Error::internal("no such branch"));
    let ui = on_feed();
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    for text in ["committing", "no such branch"] {
        let run = frame.layers()[0]
            .texts
            .iter()
            .find(|run| run.text == text)
            .expect(text);
        let under = hits.at(run.x + 1.0, run.y + 1.0);
        assert!(
            !matches!(under, Some(Target::FeedLine(Some(_), _))),
            "{text} leads to {under:?}"
        );
    }
}

#[test]
fn a_line_is_its_age_its_code_and_its_text_in_three_mono_columns() {
    let app = fed();
    let (frame, _) = view(&app, &wide(&on_feed()), window(), &mut Fonts::embedded());
    let run = |text: &str| {
        let found = frame.layers()[0].texts.iter().find(|run| run.text == text);
        found.cloned().expect(text)
    };
    let (push, commit) = (
        run("b \u{b7} push fix/two"),
        run("a \u{b7} commit fix: one"),
    );
    assert_eq!(push.x, commit.x, "the text's column is fixed");
    let codes: Vec<_> = frame.layers()[0]
        .texts
        .iter()
        .filter(|run| run.text == "git")
        .collect();
    assert_eq!(codes.len(), 2, "a code a line");
    assert_eq!(codes[0].x, codes[1].x, "and so is the code's");
    assert!(codes[0].x < push.x, "the code before the text");
    let ages = frame.layers()[0]
        .texts
        .iter()
        .filter(|run| run.y == push.y && run.x < codes[0].x);
    assert_eq!(ages.count(), 1, "the age first");
    for one in [&push, codes[0]] {
        assert_eq!(one.style.font, groove_gfx::Font::Mono, "{}", one.text);
    }
}

/// Session a's three commits, then b's push between two of its own.
pub(super) fn runs() -> groove_controllers::AppState {
    let mut app = app();
    app.session.feed = vec![
        line("a", 70, TimelineKind::Commit, "c3"),
        line("a", 60, TimelineKind::Commit, "c2"),
        line("a", 50, TimelineKind::Commit, "c1"),
        line("b", 40, TimelineKind::Commit, "d2"),
        line("b", 30, TimelineKind::Push, "fix/two"),
        line("b", 20, TimelineKind::Commit, "d1"),
    ];
    app
}

#[test]
fn back_to_back_events_of_one_kind_fold_into_one_row() {
    let drawn = in_rail(&runs(), &on_feed());
    let count = |text: &str| drawn.iter().filter(|one| *one == text).count();
    assert_eq!(
        count("commit \u{d7}3 \u{25b8}"),
        1,
        "a's three as one: {drawn:?}"
    );
    assert_eq!(count("git"), 4, "then b's three apart: {drawn:?}");
    let said = drawn
        .iter()
        .any(|one| one.ends_with("c3") || one.ends_with("c2"));
    assert!(!said, "a folded run shows none of its own: {drawn:?}");
}

#[test]
fn a_folded_run_opens_on_a_click_and_its_lines_lead_to_the_session() {
    let app = runs();
    let mut ui = on_feed();
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let key = crate::views::rail::RunKey {
        fold: crate::views::rail::Fold::Event(TimelineKind::Commit),
        newest: Timestamp::new(70),
    };
    let row = hits
        .rect_of(&Target::FeedRun(key))
        .expect("the folded commits");
    click(row, &mut ui, &app, &hits);
    let drawn = in_rail(&app, &ui);
    let has = |text: &str| drawn.iter().filter(|one| *one == text).count();
    assert_eq!(has("commit \u{d7}3 \u{25be}"), 1, "open: {drawn:?}");
    for one in ["commit c3", "commit c2", "commit c1"] {
        assert_eq!(has(one), 1, "{one}: {drawn:?}");
    }
    assert_eq!(
        (has("\u{2502}"), has("\u{2514}")),
        (2, 1),
        "hung on a tree: {drawn:?}"
    );
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let c2 = frame.layers()[0]
        .texts
        .iter()
        .find(|run| run.text == "commit c2")
        .expect("c2");
    let under = hits.at(c2.x + 1.0, c2.y + 1.0);
    assert_eq!(
        under,
        Some(Target::FeedLine(
            Some(SessionId::new("a")),
            Timestamp::new(60)
        )),
        "a line leads to a"
    );
    let row = hits.rect_of(&Target::FeedRun(key)).expect("still there");
    click(row, &mut ui, &app, &hits);
    let drawn = in_rail(&app, &ui);
    assert!(
        !drawn.iter().any(|one| one == "commit c2"),
        "folded again: {drawn:?}"
    );
}

#[test]
fn the_agent_s_turns_stay_out_of_the_feed() {
    let mut app = fed();
    app.session
        .feed
        .insert(0, line("a", 90, TimelineKind::TurnEnd, "pair the runs"));
    app.session
        .feed
        .insert(1, line("a", 80, TimelineKind::TurnStart, "pair the runs"));
    let drawn = in_rail(&app, &on_feed());
    assert!(
        !drawn.iter().any(|one| one.contains("pair the runs")),
        "{drawn:?}"
    );
    assert!(
        drawn.iter().any(|one| one == "b \u{b7} push fix/two"),
        "{drawn:?}"
    );
}

#[test]
fn the_feed_is_monochrome_but_for_its_errors() {
    let mut app = fed();
    app.errors
        .push(groove_controllers::Told::now(groove_types::Error::new(
            groove_types::ErrorKind::Internal,
            "the walk failed",
        )));
    let (frame, _) = view(&app, &on_feed(), window(), &mut Fonts::embedded());
    let rail = crate::layout::Layout::of(window(), &on_feed()).rail;
    let tokens = groove_ui_kit::base::tokens::Tokens::new(1.0);
    let styles = groove_ui_kit::base::style::Styles::new(app.config.theme(), tokens);
    let (accent, bad) = (
        styles.color(groove_ui_kit::base::style::Role::Accent),
        styles.color(groove_ui_kit::base::style::Role::Bad),
    );
    let layer = &frame.layers()[0];
    let feed = layer.texts.iter().filter(|run| run.x < rail.right());
    let held = |run: &&groove_gfx::TextRun| run.text == "[" || run.text == "]";
    assert!(
        feed.clone()
            .filter(|run| !held(run))
            .all(|run| run.style.color != accent),
        "no accent in the rail's text but the chosen tab's brackets"
    );
    let error = layer
        .texts
        .iter()
        .find(|run| run.text == "err")
        .expect("the error");
    assert_eq!(error.style.color, bad);
    let faint = styles.color(groove_ui_kit::base::style::Role::Faint);
    let code = layer
        .texts
        .iter()
        .find(|run| run.text == "git")
        .expect("a code");
    assert_eq!(code.style.color, faint, "any other code is faint");
}

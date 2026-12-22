//! The pipeline in the MR's sidebar: its stages fold over their jobs, a failed one open at first.

use groove_gfx::Fonts;
use groove_types::{CiJob, CiStage, CiState, MrState};

use super::super::moded;
use crate::hit::Target;
use crate::tests::overview::delivery::{showing, snapshot};
use crate::tests::{all_texts, click, window};
use crate::views::session::View;
use crate::views::session::mr::MrAct;
use groove_controllers::Command;
use groove_controllers::delivery_service::JobLog;

fn job(name: &str, state: CiState) -> CiJob {
    CiJob {
        id: name.into(),
        name: name.into(),
        state,
        url: String::new(),
    }
}

fn staged() -> groove_controllers::AppState {
    let mut read = snapshot(MrState::Open, Some(CiState::Failed));
    if let Some(ci) = read.ci.as_mut() {
        ci.stages = vec![
            CiStage {
                name: "check".into(),
                state: CiState::Success,
                jobs: vec![job("fmt", CiState::Success)],
            },
            CiStage {
                name: "test".into(),
                state: CiState::Failed,
                jobs: vec![
                    job("test linux", CiState::Success),
                    job("test macos", CiState::Failed),
                ],
            },
        ];
    }
    showing(MrState::Open, read)
}

#[test]
fn a_failed_stage_stands_open_on_its_jobs_and_a_passed_one_folded() {
    let app = staged();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let shown = |ui: &crate::Ui| {
        let (frame, hits) = crate::view(&app, ui, window(), &mut Fonts::embedded());
        (all_texts(&frame), hits)
    };
    let (texts, hits) = shown(&ui);
    for said in ["check", "test", "test linux", "test macos"] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    assert!(!texts.iter().any(|one| one == "fmt"), "check is folded");

    let check = Target::StageFold("check".into());
    click(hits.rect_of(&check).expect("its row"), &mut ui, &app, &hits);
    let (texts, hits) = shown(&ui);
    assert!(texts.iter().any(|one| one == "fmt"), "opened on its job");
    let test = Target::StageFold("test".into());
    click(hits.rect_of(&test).expect("its row"), &mut ui, &app, &hits);
    let (texts, _) = shown(&ui);
    assert!(
        !texts.iter().any(|one| one == "test macos"),
        "the failed one folds too"
    );
}

#[test]
fn a_job_opens_its_log_in_the_tab_and_back_brings_the_mr() {
    let mut app = staged();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    let sent = click(hits.rect_of(&open).expect("its row"), &mut ui, &app, &hits);
    let read = groove_controllers::delivery::Command::ReadJob {
        id: "test macos".into(),
        name: "test macos".into(),
    };
    assert_eq!(sent, [groove_controllers::Command::Delivery(read)]);
    assert_eq!(ui.session.view, View::Job, "the log in place of the forge");

    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    log.read("$ cargo test\nerror: the band moved\n");
    app.delivery.job = Some(log);
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(texts.iter().any(|one| one == "$ cargo test"), "{texts:?}");
    assert!(
        texts.iter().any(|one| one == "test macos"),
        "the band names it"
    );

    let back = Target::MrAct(MrAct::CloseJob);
    let sent = click(hits.rect_of(&back).expect("← MR"), &mut ui, &app, &hits);
    let close = groove_controllers::delivery::Command::CloseJob;
    assert_eq!(sent, [groove_controllers::Command::Delivery(close)]);
    assert_eq!(ui.session.view, View::Forge, "the forge again");
}

#[test]
fn enter_on_a_job_held_opens_its_log_in_the_pane_and_s_and_v_cut_one_for_it() {
    let app = staged();
    let mut ui = moded();
    (ui.session.view, ui.focus) = (View::Forge, crate::Focus::Sidebar);
    let key = |key, ui: &mut crate::Ui| crate::tests::press(key, Default::default(), ui, &app);
    key(crate::input::Key::Char('G'), &mut ui);
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    let held = crate::views::session::aside::held(&app, &ui);
    assert_eq!(held, Some(open), "G holds the last job");
    let (mut below, mut beside) = (ui.clone(), ui.clone());
    let sent = key(crate::input::Key::Enter, &mut ui);
    let read = groove_controllers::delivery::Command::ReadJob {
        id: "test macos".into(),
        name: "test macos".into(),
    };
    assert_eq!(sent, [groove_controllers::Command::Delivery(read)]);
    assert_eq!(ui.session.view, View::Job, "the log in place of the forge");
    assert_eq!(ui.session.shown(), [View::Job]);
    key(crate::input::Key::Char('s'), &mut below);
    key(crate::input::Key::Char('v'), &mut beside);
    for cut in [&below, &beside] {
        assert_eq!(cut.session.shown(), [View::Forge, View::Job]);
        assert_eq!(cut.session.view, View::Job);
    }
}

#[test]
fn a_long_log_opens_at_its_last_line_with_a_scrollbar_to_drag() {
    let mut app = staged();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    click(hits.rect_of(&open).expect("its row"), &mut ui, &app, &hits);
    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    let lines: Vec<String> = (1..=300).map(|at| format!("line {at}")).collect();
    log.read(&lines.join("\n"));
    app.delivery.job = Some(log);
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(texts.iter().any(|one| one == "line 300"), "the end shows");
    assert!(
        !texts.iter().any(|one| one == "line 1"),
        "the start is above"
    );
    let thumb = Target::Thumb(crate::hit::Scroller::Code(
        crate::views::session::Surface::Job,
    ));
    assert!(hits.rect_of(&thumb).is_some(), "its scrollbar");
}

#[test]
fn a_job_s_log_is_searched_as_a_pod_s_is() {
    let mut app = staged();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    click(hits.rect_of(&open).expect("its row"), &mut ui, &app, &hits);
    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    log.read("$ cargo test\nerror: unreachable branch\nok");
    app.delivery.job = Some(log);
    ui.settle(&app);
    crate::tests::press(
        crate::input::Key::Char('/'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    let asked = crate::tests::typed("unreachable", &mut ui, &app);
    let found = ui.session.find.as_ref().map_or(0, |find| find.hits.len());
    assert_eq!(found, 1);
    let caret = |one: &groove_controllers::Command| {
        matches!(
            one,
            groove_controllers::Command::Delivery(
                groove_controllers::delivery::Command::JobCaret { .. }
            )
        )
    };
    assert!(asked.iter().any(caret), "{asked:?}");
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        all_texts(&frame).iter().any(|one| one == "unreachable"),
        "the bar holds it"
    );
}

#[test]
fn a_match_on_a_wrapped_log_line_lands_in_sight() {
    let mut app = staged();
    let config = r#"{ "git": { "worktree_root": "~/code" }, "ui": { "wrap_code": true } }"#;
    app.config.config = Some(serde_json::from_str(config).expect("a config"));
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    click(hits.rect_of(&open).expect("its row"), &mut ui, &app, &hits);
    let long = "word ".repeat(80);
    let mut lines: Vec<String> = (0..160).map(|at| format!("{at} {long}")).collect();
    lines[120] = format!("120 needle {long}");
    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    log.read(&lines.join("\n"));
    app.delivery.job = Some(log);
    ui.settle(&app);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let keys = std::iter::once((
        crate::input::Key::Char('/'),
        crate::input::Modifiers::default(),
    ))
    .chain(
        "needle"
            .chars()
            .map(|c| (crate::input::Key::Char(c), Default::default())),
    );
    for (key, mods) in keys {
        let input = crate::input::Input::Key { key, mods };
        crate::input::handle(input, &mut ui, &app, &hits, window());
    }
    let cols = ui.session.coded().wrapping.cols();
    assert!(cols > 0 && cols < 400, "the lines wrap at {cols}");
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let rows = hits.rect_of(&Target::Code).expect("the rows");
    let runs = frame.layers().iter().flat_map(|layer| layer.texts.iter());
    let mut lines = runs.filter(|run| run.text.contains("needle") && run.y >= rows.y);
    let seen = lines.any(|run| run.y < rows.bottom());
    assert!(seen, "the matched line stands inside the rows {rows:?}");
}

#[test]
fn a_log_s_sections_are_tabs_over_its_lines() {
    let mut app = staged();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    click(hits.rect_of(&open).expect("its row"), &mut ui, &app, &hits);
    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    log.read("section_start:1:get_sources\r\u{1b}[0Kfetching\nsection_end:1:get_sources\r\u{1b}[0K\nsection_start:2:step_script\r\u{1b}[0K$ cargo test");
    app.delivery.job = Some(log);
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    for said in ["ALL", "GET SOURCES", "STEP SCRIPT"] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    let tab = Target::MrAct(MrAct::JobSection(Some(1)));
    let sent = click(hits.rect_of(&tab).expect("its tab"), &mut ui, &app, &hits);
    let shown = groove_controllers::delivery::Command::JobSection { section: Some(1) };
    assert_eq!(sent, [groove_controllers::Command::Delivery(shown)]);
}

#[test]
fn a_job_s_menu_opens_its_log_in_split_beside_the_forge() {
    let mut app = staged();
    let mut ui = moded();
    ui.session.view = View::Forge;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let open = Target::MrAct(MrAct::OpenJob("test macos".into(), "test macos".into()));
    let row = hits.rect_of(&open).expect("its row");
    let menu = crate::input::Input::Menu {
        x: row.x + row.w / 2.0,
        y: row.y + row.h / 2.0,
    };
    crate::tests::handle(menu, &mut ui, &app, &hits, window());
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(
        texts.iter().any(|one| one == "Open the log in split"),
        "{texts:?}"
    );
    let split = hits.rect_of(&Target::MenuRow(1)).expect("the second row");
    let sent = click(split, &mut ui, &app, &hits);
    assert!(
        matches!(
            sent.as_slice(),
            [groove_controllers::Command::Delivery(
                groove_controllers::delivery::Command::ReadJob { .. }
            )]
        ),
        "{sent:?}"
    );
    assert_eq!(
        ui.session.shown(),
        [View::Forge, View::Job],
        "the forge, then its log"
    );
    assert_eq!(ui.session.view, View::Job, "the log has the keys");

    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    log.read("$ cargo test\nerror: the band moved\n");
    app.delivery.job = Some(log);
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(
        texts.iter().any(|one| one == "$ cargo test"),
        "the log: {texts:?}"
    );
    assert!(
        hits.rect_of(&Target::Half(View::Forge)).is_some(),
        "the forge stays in sight"
    );
    let back = Target::MrAct(MrAct::CloseJob);
    click(hits.rect_of(&back).expect("← MR"), &mut ui, &app, &hits);
    assert_eq!(ui.session.view, View::Forge);
    assert!(!ui.session.is_split(), "the log's pane closes");
}

fn keys(pressed: &str, ui: &mut crate::Ui, app: &groove_controllers::AppState) -> Vec<Command> {
    let mut sent = Vec::new();
    for one in pressed.chars() {
        let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
        let key = crate::tests::typed_key(one);
        sent.extend(crate::input::handle(key, ui, app, &hits, window()));
    }
    sent
}

#[test]
fn gt_steps_the_change_views_and_q_leaves_a_job_s_log_or_a_commit() {
    let mut app = staged();
    let mut log = JobLog::asked("test macos".into(), "test macos".into());
    log.read("$ cargo test\n");
    app.delivery.job = Some(log);
    let mut ui = moded();
    (ui.session.view, ui.focus) = (View::Forge, crate::Focus::Middle);
    let mut seen = vec![ui.session.view];
    for _ in 0..3 {
        keys("gt", &mut ui, &app);
        seen.push(ui.session.view);
    }
    assert_eq!(seen, [View::Forge, View::Diff, View::Files, View::Job]);
    keys("gTgT", &mut ui, &app);
    assert_eq!(ui.session.view, View::Diff);
    keys("gtgt", &mut ui, &app);
    let sent = keys("q", &mut ui, &app);
    let closed = groove_controllers::delivery::Command::CloseJob;
    assert_eq!(sent, [Command::Delivery(closed)]);
    assert_eq!(ui.session.view, View::Forge);

    app.delivery.job = None;
    app.workspace.commit = Some(groove_types::CommitEntry {
        sha: "3f2a91c0".into(),
        short_sha: "3f2a91c".into(),
        message: "fix(ui): light tints\n".into(),
        author: "Alex".into(),
        at: groove_types::Timestamp::new(0),
        is_base: false,
    });
    ui.session.view = View::Diff;
    let left = groove_controllers::workspace::Command::LeaveCommit;
    assert_eq!(keys("q", &mut ui, &app), [Command::Workspace(left)]);
}

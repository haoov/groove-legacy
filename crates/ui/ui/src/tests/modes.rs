//! The session's modes: the bar of title and tabs, the agent in the middle, every tab built,
//! and the terminals at the middle's foot.

use groove_gfx::Fonts;
use groove_types::chat::Heard;

use crate::hit::Target;
use crate::layout::Layout;
use crate::tests::chat::{chat_ui, talking};
use crate::tests::{all_texts, click, window};
use crate::views::session::View;

mod diff;
mod files;
mod glyphs;
mod kubernetes;
mod mr;
mod overview;
mod pane;
mod plan;
mod split;

fn moded() -> crate::Ui {
    chat_ui()
}

#[test]
fn the_agent_takes_the_middle_from_the_top_and_its_status_line_holds_the_tabs() {
    let app = talking(vec![Heard::Said("on it".into())]);
    let ui = moded();
    let layout = Layout::of(window(), &ui);
    assert_eq!(layout.agent.y, layout.sidebar.y, "no bar over the middle");
    assert!(
        layout.agent.right() <= layout.sidebar.x,
        "the sidebar at the right"
    );
    assert!(
        layout.manual.y >= layout.agent.bottom(),
        "the terminals at the middle's foot"
    );
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    for said in ["AGENT", "on it"] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    let tab = hits.rect_of(&Target::ModeTab(crate::views::session::Mode::Agent));
    let tab = tab.expect("the agent's tab");
    assert!(
        layout.agent.contains(tab.x, tab.y),
        "on the pane's own line"
    );
}

#[test]
fn a_tab_switches_the_middle_and_no_tab_says_it_comes_next() {
    let mut app = talking(vec![Heard::Said("on it".into())]);
    let selected = app.session.selected.clone().expect("a session");
    let open = app.session.get_mut(&selected).expect("its state");
    open.clusters = vec![groove_types::Attached {
        context: "hub".into(),
        namespace: None,
    }];
    let mut ui = moded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let kubernetes = hits
        .rect_of(&Target::ModeTab(crate::views::session::Mode::Kubernetes))
        .expect("the Kubernetes tab");
    click(kubernetes, &mut ui, &app, &hits);
    assert_eq!(ui.session.view, View::KUBERNETES);
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        !all_texts(&frame).iter().any(|one| one == "on it"),
        "the transcript is out of front"
    );
    for mode in View::ALL {
        ui.session.view = mode;
        ui.settle(&app);
        let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
        let texts = all_texts(&frame);
        let pending = texts
            .iter()
            .find(|one| one.contains("comes to this layout next"));
        assert!(pending.is_none(), "{mode:?}: {pending:?}");
    }
}

#[test]
fn alt_one_to_five_pick_the_tabs_give_them_the_keys_and_the_sidebar_folds_away() {
    use crate::input::Key;
    use crate::tests::{ALT, press};
    let app = talking(vec![Heard::Said("on it".into())]);
    let mut ui = moded();
    press(Key::Char('3'), ALT, &mut ui, &app);
    assert_eq!(ui.session.view, View::Diff);
    ui.focus = crate::Focus::Sidebar;
    press(Key::Char('2'), ALT, &mut ui, &app);
    assert_eq!(ui.session.view, View::Agent);
    assert_eq!(ui.focus, crate::Focus::Middle, "the view takes the keys");
    let open = Layout::of(window(), &ui);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let edge = Target::Split(crate::layout::Edge::Aside);
    assert!(hits.rect_of(&edge).is_some(), "its edge is grabbed");
    let head = hits
        .rect_of(&Target::AsideFold)
        .expect("the sidebar's head");
    click(head, &mut ui, &app, &hits);
    let folded = Layout::of(window(), &ui);
    assert_eq!(folded.sidebar.h, 0.0, "not drawn");
    assert!(folded.agent.w > open.agent.w, "the middle takes the width");
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(hits.rect_of(&edge).is_none(), "folded, nothing to drag");
}

#[test]
fn the_sidebar_s_edge_drags_as_the_rail_s_does() {
    use crate::tests::{drag_at, pressed, release};
    let app = talking(vec![Heard::Said("on it".into())]);
    let mut ui = moded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let edge = Target::Split(crate::layout::Edge::Aside);
    let band = hits.rect_of(&edge).expect("the sidebar's edge");
    let before = Layout::of(window(), &ui).sidebar;
    let from = (band.x + band.w / 2.0, band.y + band.h / 2.0);
    pressed(from.0, from.1, &mut ui, &app, &hits);
    drag_at(from.0 - 60.0, from.1, &mut ui, &app, &hits);
    release(&mut ui, &app, &hits);
    let after = Layout::of(window(), &ui).sidebar;
    assert!(
        (after.x - (before.x - 60.0)).abs() < 2.0,
        "{before:?} → {after:?}"
    );
    assert_eq!(
        after.right(),
        before.right(),
        "its right edge stays at the window's"
    );
}

#[test]
fn with_the_rail_folded_the_middle_takes_the_rail_s_column() {
    let mut ui = moded();
    let open = Layout::of(window(), &ui);
    ui.rail.stowed = true;
    let folded = Layout::of(window(), &ui);
    assert!(folded.agent.x < open.agent.x, "the middle runs left");
    assert_eq!(
        folded.agent.x, folded.sessions.x,
        "under the rail's folded head"
    );
}

#[test]
fn the_sidebar_holds_the_model_and_the_usage_and_the_foot_stays_bare() {
    let used = Heard::Used {
        model: "claude-opus-5-5".into(),
        context: 82_002,
    };
    let mut app = talking(vec![used]);
    app.agent.agents[0].1.windows = vec![("claude-opus-5-5".into(), 1_000_000)];
    let mut ui = moded();
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(
        !texts.iter().any(|one| one == "reply"),
        "no usage line at the foot"
    );
    assert!(texts.iter().any(|one| one == "opus 5.5"), "{texts:?}");
    let model = hits.rect_of(&Target::ModelButton).expect("the model's row");
    let sidebar = Layout::of(window(), &ui).sidebar;
    assert!(
        sidebar.contains(model.x + 1.0, model.y + 1.0),
        "in the sidebar"
    );
    click(model, &mut ui, &app, &hits);
    let Some(crate::Of::Models { rows, .. }) = ui.menu().map(|one| &one.of) else {
        panic!("the models' menu");
    };
    assert!(!rows.is_empty(), "the models");
}

#[test]
fn the_command_line_stands_with_no_terminal_and_grows_with_its_rows_across_the_middle() {
    let mut ui = moded();
    let none = Layout::of(window(), &ui);
    assert!(!none.manual.is_empty(), "its head with no terminal");
    ui.session.tabs = 1;
    ui.session.used = Some(vec![crate::layout::Used {
        output: 5,
        prompt: Some(1),
    }]);
    let held = Layout::of(window(), &ui);
    assert!(held.manual.h > none.manual.h, "taller by its rows");
    assert_eq!((held.manual.x, held.manual.w), (held.agent.x, held.agent.w));
    assert!(
        held.agent.bottom() < none.agent.bottom(),
        "the middle stops over it"
    );
}

#[test]
fn the_command_line_grows_to_hold_its_terminals_list() {
    let mut ui = moded();
    ui.session.used = Some(vec![crate::layout::Used {
        output: 0,
        prompt: Some(1),
    }]);
    ui.session.tabs = 1;
    let one = Layout::of(window(), &ui);
    ui.session.tabs = 6;
    let six = Layout::of(window(), &ui);
    let tokens = window().tokens();
    let room = six.manual.h - tokens.bar;
    assert!(six.manual.h > one.manual.h, "taller for the list");
    assert!(room >= 6.0 * tokens.row, "every tab's row: {room}");
    assert!(
        six.list > 0.0 && one.list == 0.0,
        "a list with more than one tab"
    );
}

#[test]
fn an_empty_shell_at_its_prompt_stands_as_tall_as_the_agent_s_empty_line() {
    let mut ui = moded();
    ui.focus = crate::Focus::Drawer;
    ui.set_input(Some(crate::views::session::agent_pane::Band::Agent));
    let agent = Layout::of(window(), &ui).manual;
    ui.set_input(None);
    ui.session.tabs = 1;
    ui.session.used = Some(vec![crate::layout::Used {
        output: 0,
        prompt: Some(1),
    }]);
    assert_eq!(
        Layout::of(window(), &ui).manual,
        agent,
        "no gap over the prompt"
    );
}

#[test]
fn the_transcript_stays_inside_the_middle_above_the_drawer() {
    let said = (0..60).map(|at| Heard::Said(format!("step {at} done")));
    let app = talking(said.collect());
    let mut ui = moded();
    ui.session.tabs = 1;
    ui.agent.place.scroll = window().tokens().row * 10.0;
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let layout = Layout::of(window(), &ui);
    let texts = frame.layers().iter().flat_map(|one| one.texts.iter());
    let steps: Vec<_> = texts.filter(|run| run.text.starts_with("step ")).collect();
    let pane = layout.agent;
    assert!(
        steps.iter().all(|run| run.clip.y >= pane.y),
        "none under the top bar"
    );
    assert!(
        steps.iter().all(|run| run.clip.bottom() <= pane.bottom()),
        "none under the drawer"
    );
}

#[test]
fn a_folded_rail_or_sidebar_draws_nothing_and_the_middle_takes_its_room() {
    let app = talking(vec![Heard::Said("on it".into())]);
    let mut ui = moded();
    let open = Layout::of(window(), &ui);
    ui.rail.stowed = true;
    ui.session.folded = true;
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(hits.rect_of(&Target::RailFold).is_none(), "no rail head");
    assert!(
        hits.rect_of(&Target::AsideFold).is_none(),
        "no sidebar head"
    );
    let folded = Layout::of(window(), &ui);
    assert_eq!(folded.agent.x, open.sessions.x, "from the rail's column");
    assert_eq!(
        folded.agent.right(),
        open.sidebar.right(),
        "to the sidebar's edge"
    );
    assert_eq!(folded.agent.y, open.agent.y, "from the same top");
}

#[test]
fn the_agents_sent_stand_in_the_sidebar_and_no_dock_over_the_foot() {
    let sent = Heard::Subagent {
        id: "metrics".into(),
        kind: "Explore".into(),
        task: "find the metrics".into(),
    };
    let mut heard = vec![sent];
    heard.extend((0..40).map(|at| Heard::Said(format!("step {at} done"))));
    let app = talking(heard);
    let mut ui = moded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let row = hits
        .rect_of(&Target::Subagent("metrics".into()))
        .expect("its row");
    let sidebar = Layout::of(window(), &ui).sidebar;
    assert!(sidebar.contains(row.x + 1.0, row.y + 1.0), "in the sidebar");
    click(row, &mut ui, &app, &hits);
    assert_eq!(
        ui.agent.opened,
        ["metrics"],
        "its block opened, far up the conversation"
    );
}

#[test]
fn alt_o_gives_the_keys_to_the_middle_and_alt_e_to_the_sidebar_then_folds_it() {
    use crate::input::Key;
    use crate::tests::{ALT, press};
    let app = talking(Vec::new());
    let mut ui = moded();
    ui.focus = crate::Focus::Rail;
    press(Key::Char('o'), ALT, &mut ui, &app);
    assert_eq!(ui.focus, crate::Focus::Middle);
    ui.session.view = View::Diff;
    press(Key::Char('o'), ALT, &mut ui, &app);
    assert_eq!(ui.focus, crate::Focus::Middle, "on DIFF, the code");
    ui.session.view = View::Overview;
    press(Key::Char('e'), ALT, &mut ui, &app);
    ui.settle(&app);
    assert_eq!(
        ui.focus,
        crate::Focus::Sidebar,
        "the keys first, on a tab with nothing to pick"
    );
    assert!(!ui.session.folded);
    press(Key::Char('e'), ALT, &mut ui, &app);
    assert!(ui.session.folded, "then folded");
    assert_eq!(
        ui.focus,
        crate::Focus::Middle,
        "the keys back to the middle"
    );
    press(Key::Char('e'), ALT, &mut ui, &app);
    assert!(!ui.session.folded);
    assert_eq!(ui.focus, crate::Focus::Sidebar);
}

#[test]
fn every_tab_s_sidebar_scrolls_under_one_scrollbar() {
    let sent = (0..60).map(|at| Heard::Subagent {
        id: format!("a{at}"),
        kind: "Explore".into(),
        task: format!("look {at}"),
    });
    let app = talking(sent.collect());
    let mut ui = moded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let track = hits
        .rect_of(&Target::Thumb(crate::hit::Scroller::Aside))
        .expect("the agent's sidebar runs past its room");
    let mut low = track;
    low.y = track.bottom() - 1.0;
    low.h = 1.0;
    click(low, &mut ui, &app, &hits);
    let end = hits.extent(crate::hit::Scroller::Aside);
    assert!(end > 0.0);
    assert_eq!(ui.offset(crate::hit::Scroller::Aside), end);
}

#[test]
fn while_the_agent_works_the_status_line_says_what_it_does_on_every_tab() {
    let mut app = talking(vec![Heard::Look("src/dock.rs".into())]);
    app.agent.agents[0].1.activity.status = groove_types::AgentStatus::Working;
    let mut ui = moded();
    let shown = |app: &groove_controllers::AppState, ui: &crate::Ui| {
        let (frame, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
        let head = Layout::of(window(), ui).manual;
        let said = all_texts(&frame)
            .iter()
            .any(|one| one == "read src/dock.rs");
        let spot = hits
            .rect_of(&Target::ViewTab(View::Agent))
            .filter(|one| head.contains(one.x, one.y));
        (said && spot.is_some(), hits, spot)
    };
    assert!(shown(&app, &ui).0, "on AGENT too");
    ui.session.view = View::Overview;
    let (bar, hits, spot) = shown(&app, &ui);
    assert!(bar, "in the command line's head");
    click(spot.expect("its row"), &mut ui, &app, &hits);
    assert_eq!(
        ui.session.view,
        View::Agent,
        "a click brings the conversation up"
    );
    app.agent.agents[0].1.activity.status = groove_types::AgentStatus::Idle;
    ui.session.view = View::Overview;
    assert!(!shown(&app, &ui).0, "nothing once it rests");
}

#[test]
fn a_working_agent_takes_no_room_from_the_mode_s_end() {
    let mut app = talking(vec![Heard::Look("src/dock.rs".into())]);
    let mut ui = moded();
    ui.session.view = View::Overview;
    let short = crate::tests::metrics(1280, 220, 1.0);
    let far = |app: &groove_controllers::AppState| {
        let (_, hits) = crate::view(app, &ui, short, &mut Fonts::embedded());
        hits.extent(crate::hit::Scroller::Overview)
    };
    let idle = far(&app);
    assert!(idle > 0.0, "the cards overflow the short window");
    app.agent.agents[0].1.activity.status = groove_types::AgentStatus::Working;
    assert_eq!(far(&app), idle, "no bar over the end");
}

#[test]
fn change_holds_forge_diff_and_files_and_its_tab_brings_back_the_view_last_shown() {
    use crate::views::session::Mode;
    let app = talking(vec![Heard::Said("on it".into())]);
    let mut ui = moded();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let change = hits
        .rect_of(&Target::ModeTab(Mode::Change))
        .expect("the Change tab");
    click(change, &mut ui, &app, &hits);
    assert_eq!(ui.session.view, View::Diff, "Change opens on the diff");
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    for view in [View::Forge, View::Diff, View::Files] {
        let tab = hits.rect_of(&Target::ViewTab(view));
        assert!(tab.is_some(), "{view:?} on the pane's line");
    }
    let files = hits
        .rect_of(&Target::ViewTab(View::Files))
        .expect("FILES in the strip");
    click(files, &mut ui, &app, &hits);
    assert_eq!(ui.session.view, View::Files);
    ui.session.pick(View::Overview);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let change = hits
        .rect_of(&Target::ModeTab(Mode::Change))
        .expect("the Change tab");
    click(change, &mut ui, &app, &hits);
    assert_eq!(ui.session.view, View::Files, "back on the view last shown");
}

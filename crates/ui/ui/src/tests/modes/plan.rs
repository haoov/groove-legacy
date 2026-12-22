//! The PLAN card on the Overview: RESUME's summary over the steps the user ticks, adds and edits.

use groove_controllers::{AppState, Command, plan, session};
use groove_gfx::Fonts;
use groove_types::{Author, Op, Plan, Summary, Timestamp};

use super::overview::overview;
use crate::hit::Target;
use crate::input::{Key, Modifiers};
use crate::tests::chat::talking;
use crate::tests::{all_texts, click, press, typed, window};
use crate::views::session::plan::Act;

pub(super) fn planned(app: &mut AppState, plan: Plan) {
    let open = app.session.selected.clone().expect("a session");
    app.session.get_mut(&open).expect("open").plan = plan;
}

/// Two steps, the first done, under a summary.
pub(super) fn two_steps() -> Plan {
    let mut plan = Plan::default();
    let add = |text: &str| Op::Add {
        text: text.into(),
        before: None,
    };
    let ops = [add("port the dock"), add("port the prompt"), Op::Tick(1)];
    plan.apply(&ops, Author::Agent, Timestamp::now()).unwrap();
    plan.summary = Some(Summary {
        text: "The dock is done.".into(),
        written_at: Timestamp::now(),
        turns: Some(41),
    });
    plan
}

fn clicked(target: Target, ui: &mut crate::Ui, app: &AppState) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    let rect = hits
        .rect_of(&target)
        .unwrap_or_else(|| panic!("{target:?} drawn"));
    click(rect, ui, app, &hits)
}

fn changed(app: &AppState, ops: Vec<Op>) -> Vec<Command> {
    let session = app.session.selected.clone().expect("a session");
    vec![Command::Plan(plan::Command::Change { session, ops })]
}

#[test]
fn the_plan_card_asks_for_a_resume_before_one_and_its_button_asks_the_agent() {
    let app = talking(Vec::new());
    let mut ui = overview();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(
        all_texts(&frame)
            .iter()
            .any(|one| one.contains("asks the agent where"))
    );
    let id = app.session.selected.clone().expect("a session");
    let sent = clicked(Target::Resume(id.clone()), &mut ui, &app);
    let asked = session::Command::Resume { session: id };
    assert_eq!(sent, [Command::Session(asked)]);
}

#[test]
fn the_plan_card_shows_the_summary_over_the_steps_and_a_box_ticks_or_opens_a_step() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    for said in ["The dock is done.", "port the dock", "port the prompt"] {
        assert!(texts.iter().any(|one| one == said), "{said}: {texts:?}");
    }
    assert!(texts.iter().any(|one| one.contains("1 of 2")), "{texts:?}");
    assert!(texts.iter().any(|one| one.contains("from 41 turns")));
    let ticked = clicked(Target::Plan(Act::Tick(2)), &mut ui, &app);
    assert_eq!(ticked, changed(&app, vec![Op::Tick(2)]));
    let opened = clicked(Target::Plan(Act::Tick(1)), &mut ui, &app);
    assert_eq!(opened, changed(&app, vec![Op::Untick(1)]));
}

#[test]
fn add_opens_a_field_whose_enter_adds_the_step_and_stays_open_for_the_next() {
    let app = talking(Vec::new());
    let mut ui = overview();
    clicked(Target::Plan(Act::Add), &mut ui, &app);
    typed("write the tests", &mut ui, &app);
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let add = Op::Add {
        text: "write the tests".into(),
        before: None,
    };
    assert_eq!(sent, changed(&app, vec![add]));
    assert!(ui.session.planning.is_some(), "open for the next step");
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    press(Key::Escape, Modifiers::default(), &mut ui, &app);
    assert!(ui.session.planning.is_none());
}

#[test]
fn edit_fills_the_field_with_the_step_s_words_and_enter_keeps_the_new_ones() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let row = hits
        .rect_of(&Target::Plan(Act::Step(2)))
        .expect("the step's row");
    crate::input::hover(&mut ui, &hits, row.x + row.w / 2.0, row.y + row.h / 2.0);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let edit = hits
        .rect_of(&Target::Plan(Act::Edit(2)))
        .expect("the edit button on hover");
    click(edit, &mut ui, &app, &hits);
    assert_eq!(
        ui.session.planning.as_ref().unwrap().field.text(),
        "port the prompt"
    );
    typed(" too", &mut ui, &app);
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let edit = Op::Edit {
        id: 2,
        text: "port the prompt too".into(),
    };
    assert_eq!(sent, changed(&app, vec![edit]));
    assert!(ui.session.planning.is_none());
}

#[test]
fn resume_s_change_says_what_it_did_and_undo_asks_it_back() {
    let mut app = talking(Vec::new());
    let mut plan = two_steps();
    plan.apply(&[Op::Tick(2)], Author::Resume, Timestamp::now())
        .unwrap();
    planned(&mut app, plan);
    let mut ui = overview();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(
        texts.iter().any(|one| one.contains("plan ✓1 +0")),
        "{texts:?}"
    );
    let sent = clicked(Target::Plan(Act::Undo), &mut ui, &app);
    let session = app.session.selected.clone().expect("a session");
    assert_eq!(sent, [Command::Plan(plan::Command::Undo { session })]);
}

#[test]
fn the_rail_row_and_the_agent_s_sidebar_show_how_far_the_plan_went() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    let (frame, _) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(
        texts.iter().any(|one| one == "1/2"),
        "on the rail: {texts:?}"
    );
    ui.session.view = crate::views::session::View::Agent;
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = all_texts(&frame);
    assert!(texts.iter().any(|one| one == "PLAN · 1 OF 2"), "{texts:?}");
    assert!(texts.iter().any(|one| one == "1 done"), "{texts:?}");
    let tick = hits
        .rect_of(&Target::Plan(Act::Tick(2)))
        .expect("the open step's box");
    let sent = click(tick, &mut ui, &app, &hits);
    assert_eq!(sent, changed(&app, vec![Op::Tick(2)]));
}

#[test]
fn a_step_carried_above_another_moves_before_it_and_one_let_go_in_place_stays() {
    let mut app = talking(Vec::new());
    let mut plan = two_steps();
    let add = Op::Add {
        text: "push".into(),
        before: None,
    };
    plan.apply(&[add], Author::You, Timestamp::now()).unwrap();
    planned(&mut app, plan);
    let mut ui = overview();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let row = |id| {
        hits.rect_of(&Target::Plan(Act::Step(id)))
            .expect("a step's row")
    };
    let (last, first) = (row(3), row(1));
    let x = last.x + last.w / 2.0;
    crate::tests::pressed(x, last.y + last.h / 2.0, &mut ui, &app, &hits);
    crate::tests::drag_at(x, first.y + 1.0, &mut ui, &app, &hits);
    let sent = crate::tests::release(&mut ui, &app, &hits);
    let moved = Op::Move {
        id: 3,
        before: Some(1),
    };
    assert_eq!(sent, changed(&app, vec![moved]));

    crate::tests::pressed(x, last.y + last.h / 2.0, &mut ui, &app, &hits);
    crate::tests::drag_at(x, last.y + last.h - 1.0, &mut ui, &app, &hits);
    assert!(crate::tests::release(&mut ui, &app, &hits).is_empty());
}

/// `letter` picked in the held row's menu.
fn acted(letter: char, ui: &mut crate::Ui, app: &AppState) -> Vec<Command> {
    key(',', ui, app);
    key(letter, ui, app)
}

fn key(c: char, ui: &mut crate::Ui, app: &AppState) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    let key = crate::input::Input::Key {
        key: Key::Char(c),
        mods: Default::default(),
    };
    crate::input::handle(key, ui, app, &hits, window())
}

#[test]
fn a_step_held_in_normal_ticks_with_x_and_moves_with_shift_j_and_k() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    ui.focus = crate::Focus::Middle;
    key('g', &mut ui, &app);
    key('g', &mut ui, &app);
    let mut ticked = Vec::new();
    for _ in 0..40 {
        key('j', &mut ui, &app);
        ticked = acted('x', &mut ui, &app);
        if !ticked.is_empty() {
            break;
        }
    }
    assert_eq!(ticked, changed(&app, vec![Op::Untick(1)]), "the first step");
    assert_eq!(
        acted('K', &mut ui, &app),
        Vec::new(),
        "the first stays first"
    );
    let down = Op::Move {
        id: 1,
        before: None,
    };
    assert_eq!(acted('J', &mut ui, &app), changed(&app, vec![down]));
}

#[test]
fn a_step_held_stays_held_when_a_step_lands_above_it() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    ui.focus = crate::Focus::Middle;
    key('g', &mut ui, &app);
    key('g', &mut ui, &app);
    let tick = changed(&app, vec![Op::Tick(2)]);
    let held = (0..40).any(|_| {
        key('j', &mut ui, &app);
        acted('x', &mut ui, &app) == tick
    });
    assert!(held, "the second step");
    let open = app.session.selected.clone().expect("a session");
    let plan = &mut app.session.get_mut(&open).expect("open").plan;
    let above = Op::Add {
        text: "port the rail".into(),
        before: Some(1),
    };
    plan.apply(&[above], Author::Agent, Timestamp::now())
        .unwrap();
    assert_eq!(acted('x', &mut ui, &app), tick, "still the second step");
}

//! A plan's steps: added where asked, ticked, one at work, moved, and RESUME's change undone.

use crate::{Author, Op, Plan, StepState, Timestamp};

fn texts(plan: &Plan) -> Vec<&str> {
    plan.steps.iter().map(|one| one.text.as_str()).collect()
}

fn added(texts: &[&str]) -> Plan {
    let mut plan = Plan::default();
    let ops: Vec<Op> = texts
        .iter()
        .map(|text| Op::Add {
            text: text.to_string(),
            before: None,
        })
        .collect();
    plan.apply(&ops, Author::You, Timestamp::new(1)).unwrap();
    plan
}

#[test]
fn a_step_is_added_at_the_end_or_before_the_one_named() {
    let mut plan = added(&["port", "push"]);
    let before = Op::Add {
        text: "  test   it ".into(),
        before: Some(2),
    };
    plan.apply(&[before], Author::Agent, Timestamp::new(2))
        .unwrap();
    assert_eq!(texts(&plan), ["port", "test it", "push"]);
    assert_eq!(plan.steps[1].id, 3, "a new id, never reused");
    assert_eq!(plan.edited, Some((Author::Agent, Timestamp::new(2))));
}

#[test]
fn one_step_at_a_time_is_at_work_and_a_tick_counts_it_done() {
    let mut plan = added(&["port", "test", "push"]);
    plan.apply(
        &[Op::Start(1), Op::Start(2)],
        Author::Agent,
        Timestamp::new(2),
    )
    .unwrap();
    let states: Vec<StepState> = plan.steps.iter().map(|one| one.state).collect();
    assert_eq!(states, [StepState::Open, StepState::Now, StepState::Open]);
    plan.apply(&[Op::Tick(2)], Author::You, Timestamp::new(3))
        .unwrap();
    assert_eq!(plan.progress(), (1, 3));
    assert_eq!(plan.steps[1].by, Author::You);
}

#[test]
fn a_step_moves_edits_and_goes_and_a_wrong_id_changes_nothing() {
    let mut plan = added(&["port", "test", "push"]);
    let ops = [
        Op::Move {
            id: 3,
            before: Some(1),
        },
        Op::Edit {
            id: 2,
            text: "test all".into(),
        },
        Op::Remove(1),
    ];
    plan.apply(&ops, Author::You, Timestamp::new(2)).unwrap();
    assert_eq!(texts(&plan), ["push", "test all"]);
    let wrong = [Op::Tick(2), Op::Tick(9)];
    assert!(
        plan.apply(&wrong, Author::Agent, Timestamp::new(3))
            .is_err()
    );
    assert_eq!(plan.progress(), (0, 2), "all or nothing");
}

#[test]
fn resume_s_change_counts_its_ticks_and_adds_and_undoes_until_another_change() {
    let mut plan = added(&["port", "test"]);
    let ops = [
        Op::Tick(1),
        Op::Add {
            text: "push".into(),
            before: None,
        },
    ];
    plan.apply(&ops, Author::Resume, Timestamp::new(2)).unwrap();
    assert_eq!(plan.resumed(), Some((1, 1)));
    assert!(plan.undo(Timestamp::new(3)));
    assert_eq!(texts(&plan), ["port", "test"]);
    assert_eq!(plan.progress(), (0, 2));

    plan.apply(&ops, Author::Resume, Timestamp::new(4)).unwrap();
    plan.apply(&[Op::Tick(2)], Author::Agent, Timestamp::new(5))
        .unwrap();
    assert_eq!(plan.resumed(), None, "another change ends the undo");
    assert!(!plan.undo(Timestamp::new(6)));
}

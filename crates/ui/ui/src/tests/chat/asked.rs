//! What a headless agent asks, answered from its card or the keys of an empty prompt; Escape alone interrupts.

use groove_controllers::agent_service::{Event, StreamHeard, apply};
use groove_controllers::{AppState, Command, agent};
use groove_gfx::Fonts;
use groove_types::chat::{Permission, Question};
use groove_types::{SessionId, Timestamp};

use super::{chat_ui, talking};
use crate::hit::{Answering, Target};
use crate::input::{Delta, Input, handle};
use crate::input::{Key, Modifiers};
use crate::tests::{ALT, click, press, typed, window};

pub(super) fn asked(app: &mut AppState, questions: Vec<Question>) {
    asked_as(app, "r1", questions);
}

fn asked_as(app: &mut AppState, id: &str, questions: Vec<Question>) {
    running(app, (id, "cargo test"), questions);
}

fn running(app: &mut AppState, (id, command): (&str, &str), questions: Vec<Question>) {
    let launch = app.agent.agents[0].1.launch;
    let permission = Permission {
        id: id.into(),
        tool: "Bash".into(),
        detail: Some(command.into()),
        questions,
        input: serde_json::json!({"command": "cargo test"}),
    };
    let event = Event::Streamed {
        session: SessionId::new("a"),
        launch,
        heard: StreamHeard::Asks(permission),
        at: Timestamp::new(1),
    };
    apply(&mut app.agent, event);
}

fn answer(allow: bool, picked: &[&str]) -> Vec<Command> {
    let picked = picked.iter().map(|one| one.to_string()).collect();
    let id = "r1".into();
    let session = SessionId::new("a");
    vec![Command::Agent(agent::Command::Answer {
        session,
        id,
        allow,
        picked,
    })]
}

pub(super) fn question(options: &[&str]) -> Question {
    Question {
        question: "Which?".into(),
        header: "Pick".into(),
        options: options.iter().map(|one| one.to_string()).collect(),
        described: Vec::new(),
    }
}

#[test]
fn a_tool_s_ask_is_let_or_refused_from_its_card_and_from_an_empty_prompt() {
    let mut app = talking(Vec::new());
    asked(&mut app, Vec::new());
    let mut ui = chat_ui();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let allow = hits
        .rect_of(&Target::Answer("r1".into(), Answering::Allow))
        .expect("allow");
    assert_eq!(click(allow, &mut ui, &app, &hits), answer(true, &[]));
    let refuse = hits
        .rect_of(&Target::Answer("r1".into(), Answering::Refuse))
        .expect("refuse");
    assert_eq!(click(refuse, &mut ui, &app, &hits), answer(false, &[]));
    let plain = Modifiers::default();
    assert_eq!(press(Key::Enter, plain, &mut ui, &app), answer(true, &[]));
    assert_eq!(press(Key::Escape, plain, &mut ui, &app), answer(false, &[]));
    press(Key::Char('a'), ALT, &mut ui, &app);
    typed("go", &mut ui, &app);
    let said = press(Key::Enter, plain, &mut ui, &app);
    assert!(
        matches!(said[..], [Command::Agent(agent::Command::Say { .. })]),
        "{said:?}"
    );
}

#[test]
fn a_click_on_an_ask_that_no_longer_stands_first_answers_nothing() {
    let mut app = talking(Vec::new());
    asked(&mut app, Vec::new());
    let mut ui = chat_ui();
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let allow = hits
        .rect_of(&Target::Answer("r1".into(), Answering::Allow))
        .expect("allow");
    let mut later = talking(Vec::new());
    asked_as(&mut later, "r2", Vec::new());
    assert!(click(allow, &mut ui, &later, &hits).is_empty());
}

#[test]
fn a_question_s_options_are_picked_one_question_at_a_time_then_sent_together() {
    let mut app = talking(Vec::new());
    asked(
        &mut app,
        vec![question(&["Tea", "Coffee"]), question(&["Now", "Later"])],
    );
    let mut ui = chat_ui();
    let plain = Modifiers::default();
    assert!(
        press(Key::Enter, plain, &mut ui, &app).is_empty(),
        "a question needs a pick"
    );
    assert!(press(Key::Char('2'), plain, &mut ui, &app).is_empty());
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let later = Target::Answer("r1".into(), Answering::Pick("Later".into()));
    let later = hits.rect_of(&later).expect("the second question's option");
    assert_eq!(
        click(later, &mut ui, &app, &hits),
        answer(true, &["Coffee", "Later"])
    );
    assert_eq!(ui.agent.picked, None);
}

#[test]
fn escape_on_an_empty_prompt_interrupts_the_agent_when_nothing_is_asked() {
    let app = talking(Vec::new());
    let mut ui = chat_ui();
    let stop = press(Key::Escape, Modifiers::default(), &mut ui, &app);
    let session = SessionId::new("a");
    assert_eq!(
        stop,
        [Command::Agent(agent::Command::Interrupt { session })]
    );
}

#[test]
fn a_long_ask_wraps_on_its_card_and_loses_no_word() {
    let mut app = talking(Vec::new());
    asked(&mut app, Vec::new());
    let words: Vec<String> = (0..60).map(|at| format!("word{at}")).collect();
    let long = words.join(" ");
    app.agent.agents[0].1.permissions[0].detail = Some(long.clone());
    let ui = chat_ui();
    let (frame, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let drawn = crate::tests::all_texts(&frame);
    let held: Vec<&String> = drawn.iter().filter(|one| one.starts_with("word")).collect();
    assert!(held.len() > 1, "broken over several lines: {held:?}");
    let shown: Vec<&str> = held.iter().flat_map(|one| one.split(' ')).collect();
    assert_eq!(shown, words, "every word, in order");
    let allow = hits
        .rect_of(&Target::Answer("r1".into(), Answering::Allow))
        .expect("allow");
    assert!(allow.y > 0.0, "the card still fits its answers");

    let mut asking = talking(Vec::new());
    let mut one = question(&["Keep", "Drop"]);
    one.question = long.clone();
    one.described = vec![long, String::new()];
    asked(&mut asking, vec![one]);
    let (frame, _) = crate::view(&asking, &ui, window(), &mut Fonts::embedded());
    let words_drawn = crate::tests::all_texts(&frame)
        .iter()
        .filter(|one| one.contains("word59"))
        .count();
    assert_eq!(
        words_drawn, 2,
        "the question and the option's meaning, each whole"
    );
}

#[test]
fn a_command_longer_than_the_card_shows_its_last_line_once_scrolled() {
    let mut app = talking(Vec::new());
    let command: Vec<String> = (1..=60).map(|n| format!("echo line-{n}")).collect();
    running(&mut app, ("r1", &command.join("\n")), Vec::new());
    let mut ui = chat_ui();
    let shows = |ui: &crate::Ui| {
        let (frame, hits) = crate::view(&app, ui, window(), &mut Fonts::embedded());
        let last = crate::tests::all_texts(&frame).contains(&"echo line-60".to_string());
        (last, hits)
    };
    let (last, hits) = shows(&ui);
    assert!(!last, "the card keeps its height");
    let command = hits
        .rect_of(&Target::AskedCommand("r1".into()))
        .expect("the command");
    let wheel = Input::Scroll {
        x: command.x + 1.0,
        y: command.y + 1.0,
        delta: Delta::Lines {
            across: 0.0,
            down: -100.0,
        },
    };
    handle(wheel, &mut ui, &app, &hits, window());
    assert!(shows(&ui).0, "the wheel brings the last line into view");
}

#[test]
fn j_and_k_hold_a_question_s_option_and_enter_picks_the_one_held() {
    let mut app = talking(Vec::new());
    asked(&mut app, vec![question(&["Tea", "Coffee", "Milk"])]);
    let mut ui = chat_ui();
    let key = |key: Key, ui: &mut crate::Ui| {
        let (_, hits) = crate::view(&app, ui, window(), &mut Fonts::embedded());
        let input = Input::Key {
            key,
            mods: Modifiers::default(),
        };
        handle(input, ui, &app, &hits, window())
    };
    for one in [
        Key::Char('j'),
        Key::Char('j'),
        Key::Char('j'),
        Key::Char('k'),
    ] {
        assert!(key(one, &mut ui).is_empty(), "{one:?} only holds");
    }
    assert_eq!(key(Key::Enter, &mut ui), answer(true, &["Coffee"]));
}

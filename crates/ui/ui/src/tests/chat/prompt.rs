//! The agent's line in the drawer: alt+a gives it the keys, it stays while the keys go elsewhere.

use groove_controllers::{Command, agent};
use groove_gfx::Fonts;
use groove_types::chat::Heard;
use groove_types::{SessionId, Timestamp};

use super::{chat_ui, talking};
use crate::Focus;
use crate::hit::Target;
use crate::input::{Input, Key, Modifiers, handle};
use crate::tests::{ALT, click, press, typed, window};
use crate::views::grid::{Pane, Place};
use crate::views::session::agent_pane::chat::ChatPane;

#[test]
fn alt_a_gives_the_line_the_keys_and_alt_a_again_gives_them_back_to_the_middle() {
    let app = talking(Vec::new());
    let mut ui = chat_ui();
    press(Key::Char('a'), ALT, &mut ui, &app);
    assert!(ui.on_line());
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    assert!(hits.rect_of(&Target::Prompt).is_some(), "the line is drawn");
    press(Key::Char('a'), ALT, &mut ui, &app);
    assert_eq!(ui.focus, Focus::Middle);
    assert!(ui.prompting(), "the drawer keeps its line");
}

#[test]
fn escape_on_the_line_leaves_it_and_its_draft_as_they_are() {
    let app = talking(Vec::new());
    let mut ui = chat_ui();
    press(Key::Char('a'), ALT, &mut ui, &app);
    typed("half a thought", &mut ui, &app);
    assert!(press(Key::Escape, Modifiers::default(), &mut ui, &app).is_empty());
    assert!(ui.on_line(), "nothing interrupted, the line keeps the keys");
    assert_eq!(ui.agent.prompt.text(), "half a thought");
}

#[test]
fn enter_sends_the_message_and_the_line_stays() {
    let app = talking(Vec::new());
    let mut ui = chat_ui();
    press(Key::Char('a'), ALT, &mut ui, &app);
    typed("go on", &mut ui, &app);
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    let say = agent::Command::Say {
        session: SessionId::new("a"),
        text: "go on".into(),
    };
    assert_eq!(sent, [Command::Agent(say)]);
    assert!(ui.on_line());
    assert!(ui.agent.prompt.is_empty());
}

#[test]
fn sending_shows_the_end_and_j_back_in_the_conversation_holds_its_last_row() {
    let app = talking(vec![Heard::You("one".into()), Heard::Said("two".into())]);
    let mut ui = chat_ui();
    ui.agent.place = Place {
        held: Some((7, 0)),
        scroll: 120.0,
    };
    press(Key::Char('a'), ALT, &mut ui, &app);
    typed("go on", &mut ui, &app);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.agent.place, Place::default());
    press(Key::Char('a'), ALT, &mut ui, &app);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let j = Input::Key {
        key: Key::Char('j'),
        mods: Modifiers::default(),
    };
    handle(j, &mut ui, &app, &hits, window());
    let at = (hits.chat().cols, Timestamp::default());
    let grid = ChatPane::grid(&app, &ui, at).expect("the conversation");
    assert_eq!(ui.agent.place.held, grid.key_at(grid.len() - 1));
    assert_eq!(ui.agent.place.scroll, 0.0);
}

#[test]
fn the_prompt_stays_open_while_the_keys_go_elsewhere_and_alt_a_takes_them_back() {
    let app = talking(vec![groove_types::chat::Heard::Said("done".into())]);
    let mut ui = chat_ui();
    press(Key::Char('a'), ALT, &mut ui, &app);
    typed("see ", &mut ui, &app);
    press(Key::Char('r'), ALT, &mut ui, &app);
    assert!(ui.prompting(), "open while the rail has the keys");
    typed("x", &mut ui, &app);
    assert_eq!(ui.agent.prompt.text(), "see ", "the keys went to the rail");
    press(Key::Char('a'), ALT, &mut ui, &app);
    assert!(ui.prompting(), "alt+a gives the keys back first");
    typed("this", &mut ui, &app);
    assert_eq!(ui.agent.prompt.text(), "see this");
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let prompt = hits.rect_of(&Target::Prompt).expect("the prompt");
    let _ = click(prompt, &mut ui, &app, &hits);
    assert!(ui.prompting(), "a click on it keeps it");
}

#[test]
fn with_the_prompt_open_the_wheel_still_scrolls_the_transcript() {
    use crate::input::{Delta, Input, handle};
    let said = (0..60).map(|at| groove_types::chat::Heard::Said(format!("step {at} done")));
    let app = talking(said.collect());
    let mut ui = chat_ui();
    press(Key::Char('a'), ALT, &mut ui, &app);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let pane = crate::layout::Layout::of(window(), &ui).agent;
    let wheel = Input::Scroll {
        x: pane.x + pane.w / 2.0,
        y: pane.y + pane.h / 4.0,
        delta: Delta::Lines {
            across: 0.0,
            down: 3.0,
        },
    };
    handle(wheel, &mut ui, &app, &hits, window());
    assert!(ui.agent.place.scroll > 0.0, "the transcript moved");
    assert!(ui.prompting());
}

#[test]
fn a_double_click_anywhere_on_a_wrapped_prompt_selects_without_a_crash() {
    let app = talking(vec![groove_types::chat::Heard::Said("done".into())]);
    let long = "a rather long word list that wraps over the width of the prompt box ".repeat(6);
    let lines = "one\ntwo\nthree\nfour\nfive\nsix\nseven\neight\nnine\nten\n".to_string();
    for said in [long.as_str(), lines.as_str()] {
        let mut ui = chat_ui();
        press(Key::Char('a'), ALT, &mut ui, &app);
        typed(said, &mut ui, &app);
        let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
        let prompt = hits.rect_of(&Target::Prompt).expect("the prompt");
        let spots = (0..6).flat_map(|row| {
            (0..4).map(move |col| {
                let x = prompt.x + prompt.w * col as f32 / 4.0 + 2.0;
                let y = prompt.y + prompt.h * row as f32 / 6.0 + 2.0;
                groove_gfx::Rect::new(x, y, 1.0, 1.0)
            })
        });
        for spot in spots {
            for _ in 0..3 {
                let _ = click(spot, &mut ui, &app, &hits);
                let _ = crate::tests::drag_at(spot.x + 30.0, spot.y + 2.0, &mut ui, &app, &hits);
                let _ = crate::tests::release(&mut ui, &app, &hits);
                let (_, again) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
                let _ = again;
            }
        }
        assert!(ui.prompting(), "{said:?}");
    }
}

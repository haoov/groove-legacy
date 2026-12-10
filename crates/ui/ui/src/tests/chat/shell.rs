//! `$` in the prompt: what is typed runs in Groove's bash until Backspace on an empty line.

use groove_controllers::{Command, agent, shell};
use groove_gfx::Fonts;
use groove_types::SessionId;

use super::{prompt_ui, talking};
use crate::input::{Key, Modifiers};
use crate::tests::{press, typed, window};

fn run(line: &str) -> Command {
    Command::Shell(shell::Command::Run {
        session: SessionId::new("a"),
        line: line.into(),
    })
}

#[test]
fn dollar_on_an_empty_prompt_starts_the_bash_and_enter_runs_each_line_there() {
    let app = talking(Vec::new());
    let mut ui = prompt_ui();
    let bind = shell::Command::Bind {
        session: SessionId::new("a"),
    };
    assert_eq!(typed("$", &mut ui, &app), vec![Command::Shell(bind)]);
    assert!(
        ui.agent.prompt.is_empty(),
        "the $ is the mode, not a character"
    );
    crate::view(&app, &ui, window(), &mut Fonts::embedded());
    typed("ls /tmp", &mut ui, &app);
    assert_eq!(
        press(Key::Enter, Modifiers::default(), &mut ui, &app),
        vec![run("ls /tmp")]
    );
    assert!(ui.prompting(), "the prompt stays open for the next command");
    typed("cd ..", &mut ui, &app);
    assert_eq!(
        press(Key::Enter, Modifiers::default(), &mut ui, &app),
        vec![run("cd ..")]
    );
}

#[test]
fn backspace_on_the_empty_line_returns_to_the_agent() {
    let app = talking(Vec::new());
    let mut ui = prompt_ui();
    typed("$", &mut ui, &app);
    press(Key::Backspace, Modifiers::default(), &mut ui, &app);
    typed("hello", &mut ui, &app);
    let say = agent::Command::Say {
        session: SessionId::new("a"),
        text: "hello".into(),
    };
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(sent, vec![Command::Agent(say)]);
}

#[test]
fn a_dollar_after_a_backslash_goes_to_the_agent_as_a_dollar() {
    let app = talking(Vec::new());
    let mut ui = prompt_ui();
    typed("\\$HOME is wrong", &mut ui, &app);
    let say = agent::Command::Say {
        session: SessionId::new("a"),
        text: "$HOME is wrong".into(),
    };
    let sent = press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(sent, vec![Command::Agent(say)]);
}

#[test]
fn a_slash_in_a_shell_line_offers_no_command() {
    let app = talking(Vec::new());
    let mut ui = prompt_ui();
    typed("$/usr/bin/env", &mut ui, &app);
    assert_eq!(
        press(Key::Enter, Modifiers::default(), &mut ui, &app),
        vec![run("/usr/bin/env")]
    );
}

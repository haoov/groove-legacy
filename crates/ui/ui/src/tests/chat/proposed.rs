//! A command the agent proposed: a card that types it into the last terminal after `>>`, run or
//! left to edit, or drops it; its output comes back as a chip on the user's message.

use groove_controllers::{AppState, Command, shell};
use groove_types::chat::Heard;
use groove_types::{SessionId, ShellRun, fenced};

use super::{chat_ui, talking};
use crate::Focus;
use crate::hit::Target;
use crate::tests::{drawn, hit};
use crate::views::session::agent_pane::attached::parsed;
use crate::views::session::agent_pane::proposed::ProposedAct;

const LINE: &str = "kubectl get pods -n argo";

fn proposing() -> AppState {
    talking(vec![Heard::Proposed {
        id: "p1".into(),
        line: LINE.into(),
        reason: Some("the pods of argo".into()),
    }])
}

fn act(act: ProposedAct) -> Target {
    Target::Proposed("p1".into(), act)
}

/// What a click on the card types into the last terminal.
fn typed(sent: &[Command]) -> Option<&str> {
    match sent {
        [Command::Shell(shell::Command::Type { session, text, .. })] => {
            assert_eq!(*session, SessionId::new("a"));
            Some(text)
        }
        _ => None,
    }
}

#[test]
fn run_types_the_line_after_two_chevrons_and_enter_and_the_card_stands_typed() {
    let app = proposing();
    let mut ui = chat_ui();
    let (texts, _) = drawn(&app, &ui);
    assert!(texts.iter().any(|one| one.contains(LINE)), "{texts:?}");
    let sent = hit(&act(ProposedAct::Run), &mut ui, &app);
    assert_eq!(typed(&sent), Some(format!(">> {LINE}\r").as_str()));
    let (_, hits) = drawn(&app, &ui);
    assert!(hits.rect_of(&act(ProposedAct::Run)).is_none());
}

#[test]
fn edit_types_the_line_without_enter_and_gives_the_terminal_the_keys() {
    let app = proposing();
    let mut ui = chat_ui();
    let sent = hit(&act(ProposedAct::Edit), &mut ui, &app);
    assert_eq!(typed(&sent), Some(format!(">> {LINE}").as_str()));
    assert!(ui.session.manual, "the command line opens");
    assert_eq!(ui.focus, Focus::Terminal);
}

#[test]
fn drop_types_nothing_and_the_card_stays_dropped_across_frames() {
    let app = proposing();
    let mut ui = chat_ui();
    assert!(hit(&act(ProposedAct::Drop), &mut ui, &app).is_empty());
    for _ in 0..2 {
        let (_, hits) = drawn(&app, &ui);
        assert!(hits.rect_of(&act(ProposedAct::Run)).is_none());
    }
}

#[test]
fn a_sent_output_reads_back_as_one_chip_and_no_text() {
    let run = ShellRun {
        line: "echo $((6*7))".into(),
        exit: Some(0),
        lines: 1,
        output: "42\n".into(),
    };
    let text = fenced(&[run], "");
    let (chips, rest) = parsed(text.trim_end());
    assert_eq!(chips.len(), 1);
    assert!(rest.trim().is_empty(), "{rest:?}");
}

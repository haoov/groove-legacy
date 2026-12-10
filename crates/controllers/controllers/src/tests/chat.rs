//! The agent's conversation: followed from its own transcript, answered from Groove's prompt.

use std::time::Duration;

use groove_types::chat::Entry;
use groove_types::{AgentStatus, SessionId};

use crate::agent::Command;
use crate::tests::fixture::{self, until};
use crate::{AppState, Services, SyncSpawner, dispatch};

/// The explorer's agent, started on its stream.
fn started(state: &mut AppState, services: &Services, spawner: &SyncSpawner) -> SessionId {
    let id = SessionId::new("explorer-1");
    let start = Command::Start {
        session: id.clone(),
    };
    dispatch(crate::Command::Agent(start), state, services, spawner);
    until(spawner, services, state, |s| s.agent.stream(&id).is_some());
    id
}

#[test]
fn a_started_agent_follows_its_own_transcript_before_it_is_written() {
    let (home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    let cwd = state.config.worktree_root(&state.env.home);
    let path = groove_agent_service::transcript_file(home.path(), &cwd, id.as_str());
    assert_eq!(state.agent.transcript(&id), Some(path.as_path()));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let record = r#"{"type":"user","message":{"content":"cache the quotes"}}"#;
    std::fs::write(&path, format!("{record}\n")).unwrap();
    spawner.settle(Duration::from_millis(300), &mut state, &services);
    let chat = state.agent.chat(&id).unwrap();
    assert_eq!(chat.entries(), [Entry::You("cache the quotes".into())]);
}

#[test]
fn a_message_sent_from_groove_s_prompt_reaches_the_agent_and_waits_in_the_conversation() {
    let (home, spawner, services, mut state) = fixture::with_explorer();
    let id = started(&mut state, &services, &spawner);
    state.agent.follow(&id, home.path().join("session.jsonl"));
    let say = Command::Say {
        session: id.clone(),
        text: "  hello  ".into(),
    };
    dispatch(crate::Command::Agent(say), &mut state, &services, &spawner);
    let heard = || fixture::heard(home.path(), "explorer-1").map(|(_, said)| said);
    until(&spawner, &services, &mut state, |_| {
        heard() == Some(vec!["hello".into()])
    });
    let chat = state.agent.chat(&id).unwrap();
    assert_eq!(
        chat.sent(),
        ["hello"],
        "shown before the transcript says it"
    );
    assert_eq!(state.agent.status(&id), Some(AgentStatus::Working));
}

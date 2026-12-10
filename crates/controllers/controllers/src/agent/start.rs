//! An agent launched for its session: the command line, its paths, and what its stream reports.

use groove_agent_service::{Event as AgentEvent, Held, LaunchPaths, Stream, StreamHooks, launch};
use groove_types::{AgentStatus, Error, Session, SessionId, Timestamp};

use super::skills;
use crate::{AppState, Continuation, Event, Services, Spawner, apply};

/// The agent launched in a job at the worktree root; the continuation stores it or the error.
pub fn start(state: &mut AppState, spawner: &dyn Spawner, id: SessionId) {
    asking(state, spawner, id, None);
}

/// The session's agent launched with `prompt` as its first message, on the session's write line.
pub(crate) fn asking(
    state: &mut AppState,
    spawner: &dyn Spawner,
    id: SessionId,
    prompt: Option<String>,
) {
    let Some(prompt) = state.agent.hold(&id, prompt) else {
        return;
    };
    let Some(session) = state.session.get(&id).map(|o| o.session.clone()) else {
        return;
    };
    let launched = state.agent.next_launch(&id);
    let prompted = prompt.is_some();
    let sink = spawner.sink();
    let one = Launch {
        paths: paths(state),
        dirs: skills::dirs(state),
        shared: shared_copy(state),
        cwd: state.config.worktree_root(&state.env.home),
        sink,
        launched,
        session,
        prompt,
    };
    let mut turn = state.agent.writing(&id);
    spawner.spawn(Box::pin(async move {
        turn.wait().await;
        let result = tokio::spawn(launched_in(one)).await.unwrap_or_else(|e| {
            let why = format!("the agent did not launch: {e}");
            Err(Error::new(groove_types::ErrorKind::Internal, why))
        });
        turn.end();
        stored((id, launched), prompted, result)
    }));
}

/// What one launch needs, read on the main thread.
struct Launch {
    session: Session,
    paths: LaunchPaths,
    dirs: groove_skill_service::skills::Dirs,
    shared: Option<std::path::PathBuf>,
    cwd: std::path::PathBuf,
    sink: std::sync::Arc<dyn crate::Deliver>,
    launched: u64,
    prompt: Option<String>,
}

/// The launch files written and the agent spawned on its stream.
async fn launched_in(one: Launch) -> Result<Stream, Error> {
    let paths = LaunchPaths {
        plugin_dirs: groove_skill_service::skills::plugin_dirs(&one.dirs).await?,
        knowledge: groove_skill_service::listing::knowledge(one.shared.as_deref()).await,
        ..one.paths
    };
    let (session, prompt) = (&one.session, one.prompt.as_deref());
    let on_exit = on_exit(&one.sink, session, one.launched);
    let on_heard = on_heard(&one.sink, session, one.launched);
    let hooks = StreamHooks { on_heard, on_exit };
    launch(session, &paths, &one.cwd, hooks, prompt).await
}

/// The launch kept on its session, or ended when the session went; a start held meanwhile runs.
fn stored(
    (id, launched): (SessionId, u64),
    prompted: bool,
    result: Result<Stream, Error>,
) -> Continuation {
    Box::new(
        move |state: &mut AppState, _: &Services, spawner: &dyn Spawner| {
            let held = state.agent.written(&id);
            let now = Timestamp::now();
            let orphan = match state.session.get(&id) {
                Some(_) => state.agent.started((id.clone(), launched), result, now),
                None => result.ok(),
            };
            if let Some(orphan) = orphan {
                let _ = orphan.terminate();
            }
            if state.agent.stream(&id).is_some() {
                super::chat::follow_own(state, spawner, id.clone());
                if prompted {
                    state.agent.working(&id, now);
                }
            }
            chose_again(state, &id);
            match (held, state.agent.stream(&id)) {
                (Some(Some(words)), Some(stream)) => drop(stream.say(&words)),
                (Some(None), Some(_)) | (None, _) => {}
                (Some(prompt), None) => asking(state, spawner, id, prompt),
            }
        },
    )
}

/// The model the user switched to before the agent slept, set again on its new launch.
fn chose_again(state: &mut AppState, id: &SessionId) {
    if let (Some(model), Some(stream)) = (state.agent.model(id), state.agent.stream(id)) {
        let _ = stream.set_model(model);
    }
}

/// Words for the agent: said on its stream, or its first message once it starts.
pub(crate) fn tell(state: &mut AppState, spawner: &dyn Spawner, id: &SessionId, words: &str) {
    let ended = matches!(
        state.agent.status(id),
        Some(AgentStatus::Exited { .. } | AgentStatus::Error { .. })
    );
    let heard = !ended
        && state
            .agent
            .stream(id)
            .is_some_and(|one| one.say(words).is_ok());
    if heard {
        state.agent.working(id, Timestamp::now());
        return;
    }
    if let Some(stream) = state.agent.sleep(id).and_then(|one| one.stream) {
        let _ = stream.terminate();
    }
    asking(state, spawner, id.clone(), Some(words.to_string()));
}

/// The conversation of a session whose agent sleeps, read from its transcript.
pub(crate) fn show(state: &mut AppState, spawner: &dyn Spawner, id: SessionId) {
    let home = state.env.home.clone();
    let cwd = state.config.worktree_root(&home);
    spawner.spawn(Box::pin(async move {
        let found = groove_agent_service::transcript(&home, &cwd, id.as_str()).await;
        Box::new(
            move |state: &mut AppState, _: &Services, spawner: &dyn Spawner| {
                if let Some(path) = found {
                    super::chat::follow(state, spawner, id, path);
                }
            },
        ) as Continuation
    }));
}

/// How long an agent waits with nothing to do before it is ended.
const IDLE: std::time::Duration = std::time::Duration::from_secs(15 * 60);

/// The agents idle past `IDLE` ended; their conversations stay on screen.
pub fn rest(state: &mut AppState, now: Timestamp) {
    let resting = |id: &SessionId, agent: &groove_agent_service::Agent| {
        let quiet = matches!(
            agent.activity.status,
            AgentStatus::Idle | AgentStatus::Done { .. }
        );
        let waits = !state.agent.asks(id).is_empty() || !agent.permissions.is_empty();
        quiet && !waits && agent.activity.changed_at.age_at(now) >= IDLE
    };
    let idle: Vec<SessionId> = state
        .agent
        .agents
        .iter()
        .filter(|(id, agent)| resting(id, agent))
        .map(|(id, _)| id.clone())
        .collect();
    for id in idle {
        if let Some(stream) = state.agent.sleep(&id).and_then(|one| one.stream) {
            let _ = stream.terminate();
        }
    }
}

fn paths(state: &AppState) -> LaunchPaths {
    LaunchPaths {
        home: state.env.home.clone(),
        launch_dir: launch_dir(state),
        plugin_dirs: Vec::new(),
        knowledge: None,
        hosts: state
            .config
            .config
            .as_ref()
            .map(|one| one.sandbox_hosts.clone())
            .unwrap_or_default(),
        tools: state.env.tools.clone(),
    }
}

/// A write of `session`'s launch files, a panic read as an error; a start asked meanwhile waits.
pub(crate) fn rewrite(
    state: &mut AppState,
    spawner: &dyn Spawner,
    session: SessionId,
    write: impl Future<Output = Result<(), Error>> + Send + 'static,
    then: impl FnOnce(&mut AppState, &dyn Spawner, Option<Held>) + Send + 'static,
) {
    let mut turn = state.agent.writing(&session);
    spawner.spawn(Box::pin(async move {
        turn.wait().await;
        let written = tokio::spawn(write).await.unwrap_or_else(|e| {
            let why = format!("the launch files were not written: {e}");
            Err(Error::new(groove_types::ErrorKind::Internal, why))
        });
        turn.end();
        Box::new(
            move |state: &mut AppState, _: &Services, spawner: &dyn Spawner| {
                let held = state.agent.written(&session);
                if let Err(e) = written {
                    state.failed(e);
                }
                then(state, spawner, held);
            },
        ) as Continuation
    }));
}

fn shared_copy(state: &AppState) -> Option<std::path::PathBuf> {
    state.skill.shared.as_ref().map(|one| one.path.clone())
}

pub(crate) fn launch_dir(state: &AppState) -> std::path::PathBuf {
    state.env.data_dir.join("agent-launch")
}

/// What the stream says beside the transcript, applied to the launch it came from.
fn on_heard(
    sink: &std::sync::Arc<dyn crate::Deliver>,
    session: &Session,
    launch: u64,
) -> Box<dyn Fn(groove_agent_service::StreamHeard) + Send + Sync> {
    let (sink, id) = (sink.clone(), session.id.clone());
    Box::new(move |heard| {
        let session = id.clone();
        sink.deliver(Box::new(
            move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
                let at = Timestamp::now();
                let event = AgentEvent::Streamed {
                    session,
                    launch,
                    heard,
                    at,
                };
                apply(Event::Agent(event), state);
            },
        ));
    })
}

fn on_exit(
    sink: &std::sync::Arc<dyn crate::Deliver>,
    session: &Session,
    launch: u64,
) -> Box<dyn FnOnce(u32) + Send> {
    let sink = sink.clone();
    let id = session.id.clone();
    Box::new(move |code| {
        sink.deliver(Box::new(
            move |state: &mut AppState, _: &Services, _: &dyn Spawner| {
                let event = AgentEvent::Exited {
                    session: id,
                    launch,
                    code,
                    at: Timestamp::now(),
                };
                apply(Event::Agent(event), state);
            },
        ));
    })
}

//! The agent capability: each session's agent, its conversation and its asks.

mod asks;
mod chat;
mod files;
mod hooked;
pub(crate) mod launch;
mod streamed;

#[cfg(test)]
mod tests;

use groove_types::{AgentStatus, Error, HookKind, SessionActivity, SessionId, Timestamp, ToolCall};

pub use groove_agent_launch::{forget, fresh, transcript};
pub use groove_approvals::{New as NewAsk, Queue};
pub use groove_hooks::{Post, Receiver};
pub use groove_mcp::{Answer, Call, Reply, Server};
pub use groove_terminal::{Hooks, PtySpec, Select, Terminal};
pub use groove_tools as tools;
pub use groove_types::Screen;

/// The tool Claude calls to put a question to the user.
const ASKS_THE_USER: &str = "AskUserQuestion";
pub use chat::follower;
pub use files::Held;
pub use groove_agent_stream::{Heard as StreamHeard, Hooks as StreamHooks, Stream};
pub use groove_sync::Turn;
pub use groove_transcript::Heeded;
pub use launch::{LaunchPaths, launch, palette};

/// One session's agent, headless on its stream; none when the launch failed.
#[derive(Debug)]
pub struct Agent {
    pub stream: Option<Stream>,
    /// The tools the agent waits to be let run.
    pub permissions: Vec<groove_types::chat::Permission>,
    /// The commands the agent's prompt takes after `/`.
    pub commands: Vec<groove_types::chat::Slash>,
    /// How much of the plan the agent's stream says is used.
    pub limits: groove_types::chat::Limits,
    /// How many tokens each model the agent used can hold.
    pub windows: Vec<(String, u64)>,
    /// The model the user switched the agent to.
    pub chosen: Option<String>,
    pub activity: SessionActivity,
    /// When this agent was launched, which says whether a skill is newer than it.
    pub started_at: Timestamp,
    /// Which launch of its session it is, as `State::launch` numbered it.
    pub launch: u64,
}

/// The `agent` slice of `AppState`.
#[derive(Debug, Default)]
pub struct State {
    pub agents: Vec<(SessionId, Agent)>,
    /// The launches numbered so far.
    launches: u64,
    /// The launch each session waits on.
    pending: Vec<(SessionId, u64)>,
    /// The writes waiting on the user, each holding the answer it owes its agent.
    asks: Queue<Reply>,
    writes: Vec<files::Line>,
    chats: Vec<(SessionId, chat::Followed)>,
    /// The model each session's agent was switched to, kept while it sleeps.
    models: Vec<(SessionId, String)>,
}

impl State {
    pub fn agent(&self, session: &SessionId) -> Option<&Agent> {
        self.agents
            .iter()
            .find(|(id, _)| id == session)
            .map(|(_, a)| a)
    }

    pub fn activity(&self, session: &SessionId) -> Option<&SessionActivity> {
        self.agent(session).map(|a| &a.activity)
    }

    /// The status `id`'s agent stands in, when it has one.
    pub fn status(&self, id: &SessionId) -> Option<AgentStatus> {
        self.activity(id).map(|one| one.status.clone())
    }

    /// The number the next launch of `session` goes by, which its exit carries; the one it waits on.
    pub fn launch(&mut self, session: &SessionId) -> u64 {
        self.launches += 1;
        self.pending.retain(|(id, _)| id != session);
        self.pending.push((session.clone(), self.launches));
        self.launches
    }

    /// The launch's result, on the row; a stream no row takes, or one it displaces, comes back to end.
    pub fn started(
        &mut self,
        (session, launch): (SessionId, u64),
        result: Result<Stream, Error>,
        now: Timestamp,
    ) -> Option<Stream> {
        let awaited = self
            .pending
            .iter()
            .any(|one| *one == (session.clone(), launch));
        if !awaited {
            return result.ok();
        }
        self.pending.retain(|(id, _)| id != &session);
        let (stream, status) = match result {
            Ok(stream) => (Some(stream), AgentStatus::Idle),
            Err(e) => (None, AgentStatus::Error { message: e.message }),
        };
        let agent = Agent {
            stream,
            permissions: Vec::new(),
            commands: Vec::new(),
            limits: Default::default(),
            windows: Vec::new(),
            chosen: None,
            activity: activity(status, now),
            started_at: now,
            launch,
        };
        let displaced = self.end(&session).and_then(|one| one.stream);
        self.agents.push((session, agent));
        displaced
    }

    /// Removes the agent and any launch it waits on; the caller ends its stream.
    pub fn end(&mut self, session: &SessionId) -> Option<Agent> {
        self.unfollow(session);
        self.sleep(session)
    }

    /// Removes the agent but keeps its conversation on screen; the caller ends its stream.
    pub fn sleep(&mut self, session: &SessionId) -> Option<Agent> {
        self.pending.retain(|(id, _)| id != session);
        let at = self.agents.iter().position(|(id, _)| id == session)?;
        Some(self.agents.remove(at).1)
    }

    /// Whether a launch of the session's agent is on its way.
    pub fn launching(&self, session: &SessionId) -> bool {
        self.pending.iter().any(|(id, _)| id == session)
    }

    /// The model the session's agent was last switched to.
    pub fn model(&self, session: &SessionId) -> Option<&str> {
        let kept = self.models.iter().find(|(id, _)| id == session);
        kept.map(|(_, model)| model.as_str())
    }

    /// The user looked at the session: a finished turn is no longer news.
    pub fn saw(&mut self, session: &SessionId, now: Timestamp) {
        let Some(activity) = self.activity_mut(session) else {
            return;
        };
        if activity.status == (AgentStatus::Done { seen: false }) {
            activity.status = AgentStatus::Done { seen: true };
        }
        activity.seen_at = Some(now);
    }
}

pub(crate) fn activity(status: AgentStatus, now: Timestamp) -> SessionActivity {
    SessionActivity {
        status,
        tool: None,
        asks: Vec::new(),
        changed_at: now,
        seen_at: None,
    }
}

/// The agent's stream, the hook receiver and the transcript's follower speak here.
#[derive(Debug)]
pub enum Event {
    /// The process of one launch ended; a launch since then is not its to mark.
    Exited {
        session: SessionId,
        launch: u64,
        code: u32,
        at: Timestamp,
    },
    Hook {
        session: SessionId,
        kind: HookKind,
        tool: Option<ToolCall>,
        at: Timestamp,
    },
    /// One read of the session's transcript.
    Heard {
        session: SessionId,
        transcript: std::path::PathBuf,
        heard: Vec<groove_types::chat::Heard>,
    },
    /// Words sent from Groove's own prompt.
    Said { session: SessionId, text: String },
    /// What one launch's stream told beside its transcript.
    Streamed {
        session: SessionId,
        launch: u64,
        heard: StreamHeard,
        at: Timestamp,
    },
}

pub fn apply(state: &mut State, event: Event) {
    match event {
        Event::Exited {
            session,
            launch,
            code,
            at,
        } => {
            let current = state
                .agent(&session)
                .is_some_and(|one| one.launch == launch);
            if let Some(activity) = state.activity_mut(&session).filter(|_| current) {
                activity.status = AgentStatus::Exited { code: code as i32 };
                activity.changed_at = at;
            }
        }
        Event::Hook {
            session,
            kind,
            tool,
            at,
        } => {
            if let Some(activity) = state.activity_mut(&session) {
                hooked::hook(activity, kind, tool, at);
            }
        }
        Event::Heard {
            session,
            transcript,
            heard,
        } => state.heard(&session, &transcript, heard),
        Event::Said { session, text } => state.echoed(&session, text),
        Event::Streamed {
            session,
            launch,
            heard,
            at,
        } => streamed::heard(state, (&session, launch), heard, at),
    }
}

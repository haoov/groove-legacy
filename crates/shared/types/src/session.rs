use crate::{ExternalId, SessionId, Timestamp, WorktreeId};

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Session {
    pub id: SessionId,
    pub title: String,
    /// The task it is bound to; none until one is bound.
    pub task: Option<ExternalId>,
    pub created_at: Timestamp,
}

impl Session {
    /// The task this session works, if one is bound.
    pub fn task(&self) -> Option<&ExternalId> {
        self.task.as_ref()
    }

    /// Whether this session works that task.
    pub fn works(&self, task: &ExternalId) -> bool {
        self.task() == Some(task)
    }
}

/// The volatile part of a session, one leaf row per session.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SessionState {
    pub opened_at: Option<Timestamp>,
    pub seen_at: Option<Timestamp>,
    pub auto_approve: bool,
    pub selected_worktree: Option<WorktreeId>,
    /// The user marked this task as maintenance.
    #[serde(default)]
    pub maintenance: bool,
    /// The maintenance task that spawned this session.
    #[serde(default)]
    pub parent: Option<SessionId>,
    #[serde(default)]
    pub section: Section,
    /// Its place in that section, smallest first; none stands above every ranked one.
    #[serde(default)]
    pub rank: Option<i64>,
}

/// A section of the rail.
#[derive(
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Debug,
    Default,
    serde::Serialize,
    serde::Deserialize,
)]
#[serde(rename_all = "lowercase")]
pub enum Section {
    #[default]
    Active,
    Paused,
}

impl Section {
    pub const ALL: [Section; 2] = [Section::Active, Section::Paused];

    pub fn as_str(self) -> &'static str {
        match self {
            Section::Active => "active",
            Section::Paused => "paused",
        }
    }

    /// The stored word; anything unknown is active.
    pub fn parse(word: &str) -> Self {
        match word {
            "paused" => Section::Paused,
            _ => Section::Active,
        }
    }
}

/// One skill an agent can be sent, from the core plugin or the user's own.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Skill {
    /// `groove:start-task` — what the agent is sent, and the ui's key.
    pub id: String,
    pub plugin: String,
    pub name: String,
    /// What it does and when to use it, as the agent's own menu shows it.
    pub description: String,
    /// The one line the ui shows under the label; never the description.
    pub hint: String,
    pub label: String,
    /// Offered only where a task is bound (true), only where none is (false), or everywhere.
    #[serde(default)]
    pub bound: Option<bool>,
    /// The Kubernetes kinds it acts on, lower case, `*` for every one; empty for none.
    #[serde(default)]
    pub resources: Vec<String>,
    /// A skill of the user's own, which they may write again or delete.
    pub editable: bool,
    /// Given to sessions and offered in the menu; a shared skill is off until the user enables it.
    pub enabled: bool,
    /// When its file was last written.
    pub changed_at: Timestamp,
}

impl Skill {
    /// Whether this session offers it; a skill of resources is offered on them only.
    pub fn offered_to(&self, session: &Session) -> bool {
        let bound = self.bound.is_none_or(|one| one == session.task.is_some());
        bound && self.resources.is_empty()
    }

    /// Whether it acts on a resource of this Kubernetes kind.
    pub fn acts_on(&self, kind: &str) -> bool {
        let kind = kind.to_ascii_lowercase();
        self.resources.iter().any(|one| one == "*" || *one == kind)
    }
}

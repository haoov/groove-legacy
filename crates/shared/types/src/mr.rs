use crate::{Error, MrId, Result, Timestamp, WorktreeId, review_of};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Forge {
    Gitlab,
    Github,
}

impl Forge {
    pub fn as_str(self) -> &'static str {
        match self {
            Forge::Gitlab => "gitlab",
            Forge::Github => "github",
        }
    }

    /// The mark its forge puts before a merge request number.
    pub fn sigil(self) -> char {
        match self {
            Forge::Github => '#',
            Forge::Gitlab => '!',
        }
    }

    /// The forge a host names; nothing but the host decides it.
    pub fn of_host(host: &str) -> Self {
        match host.contains("github") {
            true => Forge::Github,
            false => Forge::Gitlab,
        }
    }

    /// The GraphQL endpoint of a host.
    pub fn graphql(host: &str) -> String {
        match host {
            "github.com" => "https://api.github.com/graphql".to_string(),
            host => format!("{}/api/graphql", Self::root(host)),
        }
    }

    /// A host's address: one carrying its own scheme stands as it is, the rest is https.
    pub fn root(host: &str) -> String {
        match host.starts_with("http") {
            true => host.to_string(),
            false => format!("https://{host}"),
        }
    }

    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "gitlab" => Ok(Forge::Gitlab),
            "github" => Ok(Forge::Github),
            _ => Err(Error::invalid(format!("unknown forge {name}"))),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MrState {
    Open,
    Merged,
    Closed,
}

impl MrState {
    pub const ALL: [MrState; 3] = [MrState::Open, MrState::Merged, MrState::Closed];

    /// The one word it is shown and stored as.
    pub fn as_str(self) -> &'static str {
        match self {
            MrState::Open => "open",
            MrState::Merged => "merged",
            MrState::Closed => "closed",
        }
    }

    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.as_str() == word)
    }
}

/// The one MR a worktree may have.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Mr {
    pub id: MrId,
    pub worktree: WorktreeId,
    pub forge: Forge,
    pub remote_id: String,
    pub url: String,
    pub state: MrState,
}

#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct MrApproval {
    pub approved: bool,
    pub approved_by_me: bool,
    pub approved_by: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewState {
    Requested,
    Approved,
    ChangesRequested,
    Commented,
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct Reviewer {
    pub name: String,
    pub state: ReviewState,
}

/// MR fields for the overview, the same shape on both forges.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct MrDetails {
    pub title: String,
    pub description: String,
    pub author: String,
    /// The forge's viewer opened it.
    #[serde(default)]
    pub mine: bool,
    pub source_branch: String,
    pub target_branch: String,
    pub state: MrState,
    pub draft: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub web_url: String,
    pub approval: Option<MrApproval>,
    pub reviewers: Vec<Reviewer>,
}

impl MrDetails {
    pub fn changes_requested(&self) -> bool {
        self.reviewers
            .iter()
            .any(|r| r.state == ReviewState::ChangesRequested)
    }

    pub fn review(&self) -> Option<ReviewState> {
        let approved = self.approval.as_ref().is_some_and(|one| one.approved);
        review_of(&self.reviewers, approved)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CiState {
    Pending,
    Running,
    Success,
    Failed,
    Canceled,
    Skipped,
    Unknown,
}

impl CiState {
    /// The one word a row shows for it.
    pub fn label(self) -> &'static str {
        match self {
            CiState::Pending => "pending",
            CiState::Running => "running",
            CiState::Success => "passed",
            CiState::Failed => "failed",
            CiState::Canceled => "canceled",
            CiState::Skipped => "skipped",
            CiState::Unknown => "unknown",
        }
    }

    /// The state that wins when two checks disagree.
    pub fn worst(self, other: Self) -> Self {
        match Self::rank(other) > Self::rank(self) {
            true => other,
            false => self,
        }
    }

    /// How much a state is worth showing; the higher wins.
    fn rank(state: Self) -> u8 {
        match state {
            CiState::Failed => 6,
            CiState::Running => 5,
            CiState::Pending => 4,
            CiState::Canceled => 3,
            CiState::Unknown => 2,
            CiState::Success => 1,
            CiState::Skipped => 0,
        }
    }

    pub fn is_green(self) -> bool {
        self == CiState::Success
    }
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct CiStatus {
    pub state: CiState,
    pub url: String,
    pub finished_at: Option<Timestamp>,
    /// GitLab's stages, or GitHub's workflows, in the run's order.
    #[serde(default)]
    pub stages: Vec<CiStage>,
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct CiStage {
    pub name: String,
    pub state: CiState,
    pub jobs: Vec<CiJob>,
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct CiJob {
    /// What the forge's job reads address it by.
    pub id: String,
    pub name: String,
    pub state: CiState,
    pub url: String,
}

/// One discussion thread. `notes` is never empty.
#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct MrThread {
    pub id: String,
    pub notes: Vec<MrNote>,
}

#[derive(Clone, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub struct MrNote {
    /// What the forge's writes address it by.
    #[serde(default)]
    pub id: String,
    pub author: String,
    /// The forge's viewer wrote it.
    #[serde(default)]
    pub mine: bool,
    pub body: String,
    pub created_at: Timestamp,
    pub resolved: bool,
    pub resolvable: bool,
    pub position: Option<NotePosition>,
}

/// Where a note is anchored in the diff.
#[derive(Clone, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct NotePosition {
    pub new_path: Option<String>,
    pub new_line: Option<u32>,
    pub old_path: Option<String>,
    pub old_line: Option<u32>,
    pub end_new_line: Option<u32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewVerdict {
    Approve,
    RequestChanges,
    Comment,
}

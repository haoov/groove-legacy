//! What the session's middle shows, picked from the bar's tabs.

use groove_controllers::AppState;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Overview,
    #[default]
    Agent,
    Diff,
    Files,
    Mr,
    Kubernetes,
}

impl Mode {
    pub const ALL: [Mode; 6] = [
        Mode::Overview,
        Mode::Agent,
        Mode::Diff,
        Mode::Files,
        Mode::Mr,
        Mode::Kubernetes,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Overview => "Overview",
            Mode::Agent => "Agent",
            Mode::Diff => "Diff",
            Mode::Files => "Files",
            Mode::Mr => "MR",
            Mode::Kubernetes => "Kubernetes",
        }
    }

    /// The modes the bar offers: MR with the worktree's MR, Kubernetes with a cluster held.
    pub fn offered(app: &AppState) -> Vec<Mode> {
        let clusters = app
            .session
            .selected()
            .is_some_and(|one| one.holds_clusters());
        let mr = super::mr::held(app).is_some();
        let up = |one: &Mode| match one {
            Mode::Kubernetes => clusters,
            Mode::Mr => mr,
            _ => true,
        };
        Mode::ALL.into_iter().filter(up).collect()
    }
}

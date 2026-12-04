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
    Graphs,
}

impl Mode {
    pub const ALL: [Mode; 7] = [
        Mode::Overview,
        Mode::Agent,
        Mode::Diff,
        Mode::Files,
        Mode::Mr,
        Mode::Kubernetes,
        Mode::Graphs,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Mode::Overview => "Overview",
            Mode::Agent => "Agent",
            Mode::Diff => "Diff",
            Mode::Files => "Files",
            Mode::Mr => "MR",
            Mode::Kubernetes => "Kubernetes",
            Mode::Graphs => "Graphs",
        }
    }

    /// The modes the bar offers: MR with the worktree's MR, Kubernetes with a cluster held,
    /// Graphs with a chart or a held cluster that has metrics.
    pub fn offered(app: &AppState) -> Vec<Mode> {
        let open = app.session.selected();
        let clusters = open.is_some_and(|one| one.holds_clusters());
        let graphs = open.is_some_and(|one| charted(app, one));
        let mr = super::mr::held(app).is_some();
        let up = |one: &Mode| match one {
            Mode::Kubernetes => clusters,
            Mode::Graphs => graphs,
            Mode::Mr => mr,
            _ => true,
        };
        Mode::ALL.into_iter().filter(up).collect()
    }
}

fn charted(app: &AppState, open: &groove_controllers::session_service::Open) -> bool {
    let metered = |context: &str| {
        let config = app
            .config
            .clusters()
            .iter()
            .find(|one| one.context == context);
        config.is_some_and(|one| one.metrics.is_some())
    };
    !open.charts.is_empty() || open.clusters.iter().any(|one| metered(&one.context))
}

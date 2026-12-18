//! The session's modes, a tab each, and the views a pane shows of them.

use groove_controllers::AppState;

use super::resources::ObjectView;

/// A tab of the bar: one of the session's domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Overview,
    Agent,
    Change,
    Kubernetes,
    Graphs,
}

/// What a pane shows: one view of one mode.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Overview,
    #[default]
    Agent,
    /// The worktree's MR: its card, its activity.
    Forge,
    Diff,
    Files,
    /// A pipeline job's log, while one is open.
    Job,
    /// The cluster's list or the open object; on the object's own view, or on the one pinned.
    Kubernetes(Option<ObjectView>),
    Graphs,
    /// The cluster write or pod command the session waits on, while it waits.
    Ask,
}

impl Mode {
    pub const ALL: [Mode; 5] = [
        Mode::Overview,
        Mode::Agent,
        Mode::Change,
        Mode::Kubernetes,
        Mode::Graphs,
    ];

    pub fn at(self) -> usize {
        match self {
            Mode::Overview => 0,
            Mode::Agent => 1,
            Mode::Change => 2,
            Mode::Kubernetes => 3,
            Mode::Graphs => 4,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Mode::Overview => "Overview",
            Mode::Agent => "Agent",
            Mode::Change => "Change",
            Mode::Kubernetes => "Kubernetes",
            Mode::Graphs => "Graphs",
        }
    }

    /// The view its tab opens on before one was shown.
    pub fn home(self) -> View {
        match self {
            Mode::Change => View::Diff,
            other => other.views()[0],
        }
    }

    /// Its views, in the order its strip shows them.
    pub fn views(self) -> &'static [View] {
        match self {
            Mode::Overview => &[View::Overview],
            Mode::Agent => &[View::Agent],
            Mode::Change => &[View::Forge, View::Diff, View::Files, View::Job],
            Mode::Kubernetes => &[View::KUBERNETES],
            Mode::Graphs => &[View::Graphs],
        }
    }
}

impl View {
    /// The cluster's list, or the open object on its own view.
    pub const KUBERNETES: View = View::Kubernetes(None);

    pub const ALL: [View; 9] = [
        View::Overview,
        View::Agent,
        View::Forge,
        View::Diff,
        View::Files,
        View::Job,
        View::KUBERNETES,
        View::Graphs,
        View::Ask,
    ];

    pub fn mode(self) -> Mode {
        match self {
            View::Overview => Mode::Overview,
            View::Agent => Mode::Agent,
            View::Forge | View::Diff | View::Files | View::Job => Mode::Change,
            View::Kubernetes(_) | View::Ask => Mode::Kubernetes,
            View::Graphs => Mode::Graphs,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            View::Overview => "Overview",
            View::Agent => "Agent",
            View::Forge => "Forge",
            View::Diff => "Diff",
            View::Files => "Files",
            View::Job => "Job log",
            View::Kubernetes(_) => "Kubernetes",
            View::Graphs => "Graphs",
            View::Ask => "Ask",
        }
    }

    /// Whether `offered` holds it: a pinned Kubernetes view stands while Kubernetes does.
    pub fn stands(self, offered: &[View]) -> bool {
        offered.contains(&self) || (self.kube() && offered.contains(&View::KUBERNETES))
    }

    /// Whether it is a view of the Kubernetes mode.
    pub fn kube(self) -> bool {
        matches!(self, View::Kubernetes(_))
    }

    /// The views offered: the forge with a worktree, a job's log while one is open, Kubernetes
    /// with a cluster held, Graphs with a chart or a held cluster that has metrics, the ask while
    /// a cluster write waits.
    pub fn offered(app: &AppState) -> Vec<View> {
        let open = app.session.selected();
        let clusters = open.is_some_and(|one| one.holds_clusters());
        let graphs = open.is_some_and(|one| charted(app, one));
        let forge = app.session.selected_worktree().is_some();
        let up = |one: &View| match one {
            View::Kubernetes(_) => clusters,
            View::Graphs => graphs,
            View::Forge => forge,
            View::Job => app.delivery.job.is_some(),
            View::Ask => super::review::waiting(app).is_some(),
            _ => true,
        };
        View::ALL.into_iter().filter(up).collect()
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

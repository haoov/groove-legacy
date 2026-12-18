//! What an object's tab shows, and what its logs view holds: which containers, which run, from where.

use groove_controllers::AppState;
use groove_types::{LogKey, LogRange, LogSource, PodPart};

use super::opened::Opened;

/// Which of the tab's views shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ObjectView {
    #[default]
    Describe,
    Yaml,
    Logs,
    Resources,
    Schema,
    Diff,
}

impl ObjectView {
    /// Whether the editor draws it.
    pub fn edits(self) -> bool {
        matches!(self, ObjectView::Yaml | ObjectView::Logs)
    }

    pub fn label(self) -> &'static str {
        match self {
            ObjectView::Describe => "describe",
            ObjectView::Yaml => "yaml",
            ObjectView::Logs => "logs",
            ObjectView::Resources => "resources",
            ObjectView::Schema => "schema",
            ObjectView::Diff => "diff",
        }
    }
}

/// The range picker's rows, in the order `LogRange::OFFERED` gives.
pub const RANGES: [&str; 6] = [
    "last 5m",
    "last 15m",
    "last 1h",
    "last 6h",
    "last 24h",
    "from the start",
];

#[derive(Debug, Clone, PartialEq)]
pub struct LogsUi {
    /// The containers read; none is the pod's first that is not an init one.
    pub source: Option<LogSource>,
    pub previous: bool,
    pub range: LogRange,
    /// The view stays on the last line as lines land.
    pub following: bool,
    /// The log's rows, kept across frames.
    pub counted: crate::views::grid::Counted,
    /// The last frame's row height and rows in sight, to count the lines under them.
    pub sight: std::cell::Cell<(f32, usize)>,
}

impl Default for LogsUi {
    fn default() -> Self {
        Self {
            source: None,
            previous: false,
            range: LogRange::Since(900),
            following: true,
            counted: crate::views::grid::Counted::default(),
            sight: std::cell::Cell::default(),
        }
    }
}

/// The stream the tab's logs read, once its pod is known.
pub fn log_key(app: &AppState, tab: &Opened) -> Option<LogKey> {
    let pod = tab.link.read(app)?.pod.as_deref()?;
    let source = match &tab.logs.source {
        Some(one) => one.clone(),
        None => LogSource::Container(first(pod)?),
    };
    Some(LogKey {
        context: tab.link.context.clone(),
        namespace: tab.link.namespace.clone()?,
        pod: tab.link.name.clone(),
        source,
        previous: tab.logs.previous,
        range: tab.logs.range,
    })
}

/// The container a pod's logs open on: its first that is not an init one.
pub fn first(pod: &PodPart) -> Option<String> {
    let running = pod.containers.iter().find(|one| !one.init);
    running
        .or(pod.containers.first())
        .map(|one| one.name.clone())
}

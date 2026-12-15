//! A chart a session keeps: one PromQL read on one or more contexts, and what it read.

pub mod grid;
mod range;
mod series;

pub use grid::{COLUMNS, Place};
pub use range::{ChartRange, POINTS};
pub use series::{SERIES_MAX, Series, SeriesSummary, Trend, tail};

/// The Prometheus or Thanos service of a context, reached through the API server's proxy.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MetricsService {
    pub namespace: String,
    pub name: String,
    #[serde(default = "http")]
    pub scheme: String,
    pub port: u16,
}

fn http() -> String {
    "http".into()
}

impl MetricsService {
    /// `namespace/name:port`, as Settings shows it.
    pub fn label(&self) -> String {
        format!("{}/{}:{}", self.namespace, self.name, self.port)
    }
}

/// Who put a chart on the panel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChartOrigin {
    #[default]
    Agent,
    User,
    Describe,
}

impl ChartOrigin {
    pub fn name(self) -> &'static str {
        match self {
            ChartOrigin::Agent => "agent",
            ChartOrigin::User => "you",
            ChartOrigin::Describe => "describe",
        }
    }

    pub fn parse(name: &str) -> Self {
        match name {
            "you" | "user" => ChartOrigin::User,
            "describe" => ChartOrigin::Describe,
            _ => ChartOrigin::Agent,
        }
    }
}

/// One card of a session's graphs panel.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Chart {
    pub id: i64,
    pub title: String,
    pub unit: String,
    pub promql: String,
    /// The contexts the query runs on, each drawn in its hue.
    pub contexts: Vec<String>,
    pub origin: ChartOrigin,
    pub place: Place,
}

/// A chart not stored yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewChart {
    pub title: String,
    pub unit: String,
    pub promql: String,
    pub contexts: Vec<String>,
    pub origin: ChartOrigin,
    /// Its width in columns and height in rows.
    pub size: (u8, u8),
}

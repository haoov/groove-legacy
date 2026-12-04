//! A chart's lines valued at a moment, highest first: what its tip and the sidebar read.

use groove_types::Chart;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::short;

use super::card::Line;

/// The most lines a tip reads, the rest counted.
const TIP_LINES: usize = 10;

/// Each line's index and value at `at`, else at its last point: highest first, none last.
pub(super) fn ranked(lines: &[Line], at: Option<i64>) -> Vec<(usize, Option<f64>)> {
    let value = |line: &Line| match at {
        Some(moment) => line.series.at(moment),
        None => line.series.points.last().map(|(_, value)| *value),
    };
    let mut out: Vec<_> = lines.iter().map(value).enumerate().collect();
    out.sort_by(|(_, one), (_, two)| match (one, two) {
        (Some(one), Some(two)) => two.total_cmp(one),
        (one, two) => two.is_some().cmp(&one.is_some()),
    });
    out
}

/// A value and its unit, as the tip and the sidebar read it.
pub(super) fn valued(value: Option<f64>, unit: &str) -> String {
    match (value, unit.is_empty()) {
        (None, _) => "–".into(),
        (Some(one), true) => short(one),
        (Some(one), false) => format!("{} {unit}", short(one)),
    }
}

pub(super) fn tip(one: &Chart, lines: &[Line], at: i64) -> Vec<(String, String, Role)> {
    let read = |(index, value): (usize, Option<f64>)| {
        let line = &lines[index];
        (line.name.clone(), valued(value, &one.unit), line.role)
    };
    let ranked = ranked(lines, Some(at));
    let mut out: Vec<_> = ranked.into_iter().take(TIP_LINES).map(read).collect();
    if lines.len() > TIP_LINES {
        let more = format!("{} more", lines.len() - TIP_LINES);
        out.push((more, String::new(), Role::Faint));
    }
    out
}

//! An Application's filters, a tab each with its count, pinned over its rows.

use groove_controllers::AppState;
use groove_controllers::cluster_service::Treed;
use groove_types::{AppPart, ResourceHealth};
use groove_ui_kit::base::style::Role;

use super::super::Filter;
use super::super::opened::Opened;
use super::stages;
use crate::hit::Target;
use crate::views::grid::{Row, Span};

/// The Application, and each of its resources' health as last read.
pub(super) type Held<'a> = (&'a AppPart, &'a [ResourceHealth]);

/// The Application the tab holds, its resources' health, and the health read.
pub(super) fn read<'a>(app: &'a AppState, tab: &Opened) -> Option<(Held<'a>, Option<&'a Treed>)> {
    let part = tab.link.read(app)?.app.as_deref()?;
    let read = app.cluster.store.trees.get(&tab.link.pod());
    let health = match read {
        Some(Ok(all)) => all.as_slice(),
        _ => &[],
    };
    Some(((part, health), read))
}

/// A tab a filter, each in its colour and with its count; at the right, a refused health read.
pub(super) fn strip(app: &AppState, tab: &Opened) -> Option<Row<'static>> {
    let ((part, health), read) = read(app, tab)?;
    let on = tab.argo.filter(part, health);
    let mut row = Row::blank();
    for filter in Filter::OFFERED {
        let count = match filter {
            Filter::Syncing => stages::remaining(part),
            _ => part
                .resources
                .iter()
                .filter(|one| filter.holds(health, one))
                .count(),
        };
        let role = match filter {
            Filter::Degraded => Role::Bad,
            Filter::OutOfSync => Role::Warn,
            Filter::Syncing => Role::Working,
            Filter::All => Role::Muted,
        };
        let target = Target::ArgoFilter(filter);
        let (open, close, role) = match filter == on {
            true => ("[", "]", Role::Text),
            false => (" ", " ", role),
        };
        let label = format!("{} · {count}", filter.label());
        row.push(Span::sign(open, Role::Accent).on(target.clone()))
            .push(Span::named(label, role).on(target.clone()))
            .push(Span::sign(close, Role::Accent).on(target))
            .push(Span::gap(1));
    }
    let at = Filter::OFFERED
        .iter()
        .position(|one| *one == on)
        .unwrap_or_default();
    let side = |at: usize| Target::ArgoFilter(Filter::OFFERED[at.min(Filter::OFFERED.len() - 1)]);
    row.sides = Some([side(at.saturating_sub(1)), side(at + 1)]);
    let off = super::off_hub(app, &tab.link.context);
    row.end.extend(health_read((read, off.as_deref())));
    Some(row)
}

/// Why no health shows: the Application is off the hub, or the first line Argo CD refused it with.
fn health_read((read, off): (Option<&Treed>, Option<&str>)) -> Option<Span<'static>> {
    if let Some(off) = off {
        return Some(Span::thin(format!("no health: {off}"), Role::Warn));
    }
    let Err(why) = read? else {
        return None;
    };
    let first = why.lines().next().unwrap_or_default();
    Some(Span::thin(format!("no health: {first}"), Role::Warn))
}

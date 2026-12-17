//! The described view: a block each section, under a rule that folds it.

use groove_controllers::AppState;
use groove_types::Described;
use groove_ui_kit::base::style::Role;

use super::super::opened::{Opened, Section};
use super::read::{events, usage};
use super::{argo, containers, destined, relations, revisions, sections};
use crate::hit::Target;
use crate::views::grid::{Fold, Ground, Look, Row, Span, key_of};

/// A section: what its rule says after the fold, the ground it stands on, its rows.
pub(super) struct Part<'a> {
    pub section: Section,
    pub said: Vec<Span<'a>>,
    pub ground: Ground,
    /// Whether its rows stand on its ground, as its rule does.
    pub whole: bool,
    pub rows: Vec<Row<'a>>,
}

impl<'a> Part<'a> {
    pub(super) fn new(section: Section, rows: Vec<Row<'a>>) -> Self {
        let title = match section {
            Section::Policy => "SYNC POLICY".to_string(),
            other => format!("{other:?}").to_uppercase(),
        };
        Self {
            section,
            said: vec![Span::named(title, Role::Text)],
            ground: Ground::Plain,
            whole: false,
            rows,
        }
    }

    pub(super) fn count(mut self, count: usize) -> Self {
        self.said
            .push(Span::thin(format!(" · {count}"), Role::Faint));
        self
    }

    pub(super) fn note(mut self, note: String, role: Role) -> Self {
        self.said.extend([Span::gap(2), Span::thin(note, role)]);
        self
    }
}

/// Each section's rows, a block each under the section's key.
pub(super) fn blocks(
    app: &AppState,
    (tab, object): (&Opened, &Described),
    cols: usize,
) -> Vec<(u64, Vec<Row<'static>>)> {
    let parts = parts(app, (tab, object), cols);
    parts
        .into_iter()
        .map(|part| laid(part, tab, cols))
        .collect()
}

/// The section's rule, then its rows unless it is folded, then a blank.
fn laid<'a>(part: Part<'a>, tab: &Opened, cols: usize) -> (u64, Vec<Row<'a>>) {
    let open = !tab.shut.contains(&part.section);
    let target = Target::ResourceSection(part.section);
    let (ground, whole) = (part.ground, part.whole);
    let fold = Fold::new(Look::Rule(Role::Ghost), part.said, (target, open));
    let mut rows = fold.rows(cols, || part.rows);
    for (at, row) in rows.iter_mut().enumerate() {
        if at == 0 || whole {
            row.ground = ground;
        }
    }
    rows.push(Row::blank());
    (key_of(part.section), rows)
}

/// Each section the object has, in order.
fn parts(app: &AppState, (tab, object): (&Opened, &Described), cols: usize) -> Vec<Part<'static>> {
    let pod = object.pod.as_deref();
    let argo = object.app.as_deref();
    let mut parts = argo.map(argo::parts).unwrap_or_default();
    if let Some(pod) = pod {
        let rows = sections::conditions(&pod.conditions);
        parts.push(Part::new(Section::Conditions, rows).count(pod.conditions.len()));
    }
    parts.extend(argo.map(|one| revisions::part(app, tab, one)));
    let windows = app.cluster.store.windows.get(&tab.link.pod());
    parts.extend(argo.map(|one| argo::policy(one, windows.map(|(read, _)| read))));
    let facts = match argo {
        Some(one) => {
            let context = destined::context(app, &tab.link.context, &one.destination);
            argo::facts(one, context, app.cluster.found.is_some())
        }
        None => sections::summary(app, tab, object),
    };
    parts.push(Part::new(Section::Summary, sections::facts(facts)));
    if let Some(pod) = pod {
        let rows = containers::rows(tab, pod, usage(app, tab).as_ref());
        parts.push(Part::new(Section::Containers, rows).count(pod.containers.len()));
    }
    for (section, pairs) in [
        (Section::Labels, &object.labels),
        (Section::Annotations, &object.annotations),
    ] {
        parts.push(Part::new(section, sections::pairs(pairs, cols)).count(pairs.len()));
    }
    if argo.is_none() {
        let related = relations::related(app, tab, object);
        let part = Part::new(Section::Relations, related.rows).count(related.total);
        parts.push(match related.owner {
            Some(owner) => part.note(owner, Role::Faint),
            None => part,
        });
    }
    parts.push(happened(app, (tab, object)));
    parts
}

/// The events about the object, warnings first, and how many warn.
fn happened(app: &AppState, (tab, object): (&Opened, &Described)) -> Part<'static> {
    let events = events(app, tab, object);
    let rows: Vec<_> = events.iter().filter_map(|one| one.event.as_ref()).collect();
    let warned = rows.iter().filter(|one| one.warning).count();
    let part = Part::new(Section::Events, sections::events(&rows)).count(rows.len());
    match warned {
        0 => part,
        _ => part.note(format!("{warned} warning"), Role::Warn),
    }
}

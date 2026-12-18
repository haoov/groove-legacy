//! The described view: a block each section, under a rule that folds it.

use groove_controllers::AppState;
use groove_types::Described;
use groove_ui_kit::base::style::Role;

use super::super::opened::{Opened, Section};
use super::read::{events, usage};
use super::{argo, containers, destined, managed, relations, revisions, sections};
use crate::hit::Target;
use crate::views::grid::{Fold, Ground, Itemed, Look, Row, Span, key_of, whole};

/// A section: what its rule says after the fold, the ground it stands on, its rows.
pub(super) struct Part<'a> {
    pub section: Section,
    pub said: Vec<Span<'a>>,
    pub ground: Ground,
    /// Whether its rows stand on its ground, as its rule does.
    pub whole: bool,
    pub items: Itemed<'a>,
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
            items: whole(rows),
        }
    }

    /// The section with each run of rows under one id an item of its own.
    pub(super) fn keyed(
        section: Section,
        ids: impl IntoIterator<Item = u64>,
        rows: Vec<Row<'a>>,
    ) -> Self {
        let mut part = Self::new(section, Vec::new());
        part.items = items(ids, rows);
        part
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
) -> Vec<(u64, Itemed<'static>)> {
    let parts = parts(app, (tab, object), cols);
    parts
        .into_iter()
        .map(|part| laid(part, tab, cols))
        .collect()
}

/// The section's rule, then its rows unless it is folded, then a blank.
fn laid<'a>(part: Part<'a>, tab: &Opened, cols: usize) -> (u64, Itemed<'a>) {
    let open = !tab.shut.contains(&part.section);
    let target = Target::ResourceSection(part.section);
    let (ground, whole) = (part.ground, part.whole);
    let fold = Fold::new(Look::Rule(Role::Ghost), part.said, (target, open));
    let mut items = fold.items((cols, managed::RULE), || part.items);
    for (at, (_, rows)) in items.iter_mut().enumerate() {
        for row in rows.iter_mut().filter(|_| at == 0 || whole) {
            row.ground = ground;
        }
    }
    items.push((managed::BLANK, vec![Row::blank()]));
    (key_of(part.section), items)
}

/// `rows` as items, each run under one id an item, an id met again taken anew.
fn items<'a>(ids: impl IntoIterator<Item = u64>, rows: Vec<Row<'a>>) -> Itemed<'a> {
    let mut out: Itemed = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut last = None;
    for (mut id, row) in ids.into_iter().zip(rows) {
        if last == Some(id)
            && let Some((_, rows)) = out.last_mut()
        {
            rows.push(row);
            continue;
        }
        last = Some(id);
        while !seen.insert(id) {
            id = key_of(id);
        }
        out.push((id, vec![row]));
    }
    out
}

/// Each section the object has, in order.
fn parts(app: &AppState, (tab, object): (&Opened, &Described), cols: usize) -> Vec<Part<'static>> {
    let pod = object.pod.as_deref();
    let argo = object.app.as_deref();
    let mut parts = argo.map(argo::parts).unwrap_or_default();
    if let Some(pod) = pod {
        let rows = sections::conditions(&pod.conditions);
        let ids = pod.conditions.iter().map(|one| key_of(&one.kind));
        parts.push(Part::keyed(Section::Conditions, ids, rows).count(pod.conditions.len()));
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
    let ids: Vec<u64> = facts.iter().map(|one| key_of(one.key)).collect();
    parts.push(Part::keyed(Section::Summary, ids, sections::facts(facts)));
    if let Some(pod) = pod {
        let (ids, rows) = containers::rows(tab, pod, usage(app, tab).as_ref());
        parts.push(Part::keyed(Section::Containers, ids, rows).count(pod.containers.len()));
    }
    for (section, pairs) in [
        (Section::Labels, &object.labels),
        (Section::Annotations, &object.annotations),
    ] {
        let ids = pairs.iter().map(|(key, _)| key_of(key));
        let part = Part::keyed(section, ids, sections::pairs(pairs, cols));
        parts.push(part.count(pairs.len()));
    }
    if argo.is_none() {
        let related = relations::related(app, tab, object);
        let part = Part::keyed(Section::Relations, related.ids, related.rows);
        let part = part.count(related.total);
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
    let ids = rows
        .iter()
        .map(|one| key_of((&one.reason, &one.about, &one.message)));
    let part = Part::keyed(Section::Events, ids, sections::events(&rows)).count(rows.len());
    match warned {
        0 => part,
        _ => part.note(format!("{warned} warning"), Role::Warn),
    }
}

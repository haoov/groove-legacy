//! The described view's rows: facts, conditions, keys and values, events.

use groove_controllers::AppState;
use groove_types::{Condition, Described, EventRow, PodPart, Timestamp};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::super::around::{helm_release, lineage};
use super::super::health::{colour, status_colour};
use super::super::opened::{Link, Opened, Opens};
use crate::hit::Target;
use crate::views::grid::rule::cut_end;
use crate::views::grid::{AGED, Face, Row, Since, Span, Table};

/// One fact of the summary: its key, its value in its colour, the tab it opens.
pub(super) struct Fact {
    pub(super) key: &'static str,
    value: String,
    role: Role,
    open: Option<Link>,
    aged: Option<Timestamp>,
}

impl Fact {
    pub(super) fn new(key: &'static str, value: String, role: Role) -> Self {
        Self {
            key,
            value,
            role,
            open: None,
            aged: None,
        }
    }

    fn opens(self, open: Option<Link>) -> Self {
        Self { open, ..self }
    }

    fn aged(self, at: Timestamp) -> Self {
        Self {
            aged: Some(at),
            ..self
        }
    }

    /// What a click copies: a name or an address, never a count or an age.
    fn copied(&self) -> Option<&str> {
        let head = self.value.split(" · ").next();
        match self.key {
            "node" | "pod ip" | "qos" => Some(&self.value),
            "helm" | "priority" | "destination" => head,
            _ => None,
        }
    }
}

/// One fact a row, its key then its value; `y` copies the value.
pub(super) fn facts(facts: Vec<Fact>) -> Vec<Row<'static>> {
    let keys = facts.iter().map(|one| one.key.len()).max().unwrap_or(0) + 2;
    facts.into_iter().map(|one| fact(one, keys)).collect()
}

fn fact(one: Fact, keys: usize) -> Row<'static> {
    let key = Span::sign(one.key, Role::Ghost);
    let mut row = Row::of(vec![Span::gap(2), key, Span::gap(keys - one.key.len())]);
    let Some(copied) = one.copied().map(str::to_string) else {
        row.push(Span::thin(one.value, one.role));
        if let Some(at) = one.aged {
            row.push(Span::since(Since::Aged(at), one.role));
            row.push(Span::thin(" ago", one.role));
        }
        return row;
    };
    let opens = one.open.clone().map(|link| Box::new(Opens::Object(link)));
    let rest = one.value[copied.len()..].to_string();
    let mut value = Span::thin(copied.clone(), one.role);
    if one.open.is_some() {
        value = value.face(Face::Link);
    }
    row.push(value.on(Target::ResourceCopy(copied, opens)).lit());
    if !rest.is_empty() {
        row.push(Span::sign(rest, one.role));
    }
    row.enter = one.open.map(|link| Target::ResourceOpen(Box::new(link)));
    row
}

/// A condition a row: met or not, its name, why where it is not met; since when at the end.
pub(super) fn conditions(all: &[Condition]) -> Vec<Row<'static>> {
    let cells = all.iter().map(|one| {
        let (mark, role, name) = match one.met {
            true => (Mark::Met, Role::Ok, Role::Muted),
            false => (Mark::Unmet, Role::Bad, Role::Text),
        };
        let why = one.reason.clone().filter(|_| !one.met).unwrap_or_default();
        vec![
            Span::icon(mark, role),
            Span::named(one.kind.clone(), name),
            Span::thin(why, Role::Muted),
        ]
    });
    let since = all.iter().map(|one| one.since);
    let rows = Table::listed(cells.collect()).into_iter().zip(since);
    rows.map(|(cells, since)| ended(cells, since)).collect()
}

/// `cells` from cell 2, `end` against the right.
pub(super) fn ended(cells: Vec<Span<'static>>, end: Option<Timestamp>) -> Row<'static> {
    let mut row = Row::of(vec![Span::gap(2)]);
    row.spans.extend(cells);
    let aged = |at| Span {
        kept: false,
        ..Span::since(Since::Aged(at), Role::Ghost)
    };
    row.end = end.map(aged).into_iter().collect();
    row
}

/// The summary's facts: a pod's state and place, a workload's replicas; the Helm release.
pub(super) fn summary(app: &AppState, tab: &Opened, object: &Described) -> Vec<Fact> {
    let mut out = Vec::new();
    let mut add = |fact| out.push(fact);
    if let Some(pod) = &object.pod {
        pod_facts(app, tab, pod, &mut add);
    } else if let Some((ready, desired)) = object.replicas {
        let role = colour(groove_types::count_health(ready, desired));
        add(Fact::new("ready", format!("{ready}/{desired}"), role));
    }
    if let Some(created) = object.created {
        add(Fact::new("created", String::new(), Role::Text).aged(created));
    }
    if let Some((namespace, name)) = helm_release(object, &lineage(app, &tab.link, object)) {
        let release = (tab.link.context.clone(), namespace, name.clone());
        let revision = app.cluster.store.follows.helm(&release).flatten();
        let value = revision.map_or(name.clone(), |one| format!("{name} · rev {one}"));
        add(Fact::new("helm", value, Role::Text));
    }
    out
}

fn pod_facts(app: &AppState, tab: &Opened, pod: &PodPart, add: &mut dyn FnMut(Fact)) {
    add(Fact::new(
        "status",
        pod.status.clone(),
        status_colour(&pod.status),
    ));
    let running = pod.containers.iter().filter(|one| !one.init);
    let (ready, all) = running.fold((0, 0), |(ready, all), one| {
        (ready + i64::from(one.ready), all + 1)
    });
    let role = colour(groove_types::count_health(ready, all));
    add(Fact::new("ready", format!("{ready}/{all}"), role));
    let restarts: u32 = pod.containers.iter().map(|one| one.restarts).sum();
    let role = if restarts > 0 { Role::Bad } else { Role::Text };
    let last = pod
        .containers
        .iter()
        .filter_map(|one| one.last.as_ref()?.at)
        .max();
    add(match last {
        Some(at) => Fact::new("restarts", format!("{restarts} · last "), role).aged(at),
        None => Fact::new("restarts", restarts.to_string(), role),
    });
    placed(app, tab, pod, add);
}

/// Where the pod runs and since when.
fn placed(app: &AppState, tab: &Opened, pod: &PodPart, add: &mut dyn FnMut(Fact)) {
    if let Some(node) = &pod.node {
        let open = app
            .cluster
            .store
            .served(&tab.link.context, "", "Node")
            .map(|kind| Link {
                context: tab.link.context.clone(),
                kind,
                namespace: None,
                name: node.clone(),
            });
        add(Fact::new("node", node.clone(), Role::Accent).opens(open));
    }
    let facts = [("pod ip", pod.ip.clone()), ("qos", pod.qos.clone())];
    for (key, value) in facts
        .into_iter()
        .filter_map(|(key, value)| Some((key, value?)))
    {
        add(Fact::new(key, value, Role::Text));
    }
    if let Some(started) = pod.started {
        add(Fact::new("started", String::new(), Role::Text).aged(started));
    }
    if let Some((class, value)) = &pod.priority {
        add(Fact::new(
            "priority",
            format!("{class} · {value}"),
            Role::Muted,
        ));
    }
}

/// A key and its value a row, the keys at most half of `cols` wide; `y` copies the value.
pub(super) fn pairs(all: &[(String, String)], cols: usize) -> Vec<Row<'static>> {
    let widest = all.iter().map(|(key, _)| key.chars().count()).max();
    let keys = (widest.unwrap_or(0) + 2).min(cols / 2).max(3);
    let pair = |(key, value): &(String, String)| {
        let shown = cut_end(key, keys - 2);
        let pad = keys - shown.chars().count();
        let copy = |text: &String| Target::ResourceCopy(text.clone(), None);
        Row::of(vec![
            Span::gap(2),
            Span::sign(shown, Role::Ghost).on(copy(key)).lit(),
            Span::gap(pad),
            Span::thin(value.clone(), Role::Text).on(copy(value)).lit(),
        ])
    };
    all.iter().map(pair).collect()
}

/// An event a row: a warning's mark, its reason, how often, how long ago, and what it says.
pub(super) fn events(all: &[&EventRow]) -> Vec<Row<'static>> {
    let cells = all.iter().map(|one| {
        let (mark, role) = match one.warning {
            true => (Span::icon(Mark::Warnings, Role::Warn), Role::Text),
            false => (Span::gap(1), Role::Muted),
        };
        let when = match one.last {
            Some(at) => Span::since_in(Since::Aged(at), Role::Ghost, AGED),
            None => Span::gap(AGED),
        };
        let message = Target::ResourceCopy(one.message.clone(), None);
        vec![
            mark,
            Span::sign(one.reason.clone(), role).face(Face::Named),
            Span::sign(format!("×{}", one.count), Role::Ghost),
            Span {
                kept: false,
                ..when
            },
            Span::thin(one.message.clone(), role).on(message).lit(),
        ]
    });
    let rows = Table::listed(cells.collect()).into_iter();
    rows.map(|cells| ended(cells, None)).collect()
}

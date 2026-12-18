//! What the object stands among: what owns it, what it uses, what uses it.

use groove_controllers::AppState;
use groove_types::Described;
use groove_ui_kit::base::style::Role;

use super::super::around::lineage;
use super::super::opened::{Link, Opened, Opens};
use crate::hit::Target;
use crate::views::grid::{Face, Fold, Look, Row, Span, key_of};

/// One object it stands among: a tag, a name, what it says, the tab it opens; set in by `depth`.
pub(super) struct Entry {
    depth: usize,
    tag: String,
    name: String,
    status: Option<(String, Role)>,
    open: Option<Link>,
}

/// Each group's row, which folds, then its objects, with each row's id; their count; the first owner.
pub(super) struct Related {
    pub rows: Vec<Row<'static>>,
    pub ids: Vec<u64>,
    pub total: usize,
    pub owner: Option<String>,
}

pub(super) fn related(app: &AppState, tab: &Opened, object: &Described) -> Related {
    let mut uses = Vec::new();
    let mut used = Vec::new();
    if let Some(pod) = &object.pod {
        for one in &pod.uses {
            let open = uses_link(app, &tab.link, &one.tag, &one.name);
            let how = (one.how.join(" · "), Role::Muted);
            uses.push(entry(&one.tag, &one.name, Some(how), open));
        }
        let namespace = tab.link.namespace.as_deref();
        let store = &app.cluster.store;
        for name in store.selecting(&tab.link.context, namespace, object) {
            let link = link_to(app, &tab.link, "Service", &name, true);
            used.push(entry("svc", &name, None, link));
        }
    }
    let owned = owned(app, tab, object);
    let owner = owned
        .first()
        .map(|one| format!("owned by {}/{}", one.tag, one.name));
    let groups = [("owned by", owned), ("uses", uses), ("used by", used)];
    let groups: Vec<_> = groups
        .into_iter()
        .filter(|(_, all)| !all.is_empty())
        .collect();
    let tags = groups
        .iter()
        .flat_map(|(_, all)| all.iter().map(|one| one.tag.len()));
    let tags = tags.max().unwrap_or(0) + 2;
    let mut related = Related {
        rows: Vec::new(),
        ids: Vec::new(),
        total: 0,
        owner,
    };
    for (title, entries) in groups {
        related.total += entries.len();
        let ids = entries
            .iter()
            .map(|one| key_of((title, &one.tag, &one.name)));
        related.ids.push(key_of(title));
        if !tab.folded(&key(title), false) {
            related.ids.extend(ids);
        }
        related.rows.extend(group(tab, (title, entries), tags));
    }
    related
}

/// A group's row, which folds, then its objects unless it is folded.
fn group(
    tab: &Opened,
    (title, entries): (&'static str, Vec<Entry>),
    tags: usize,
) -> Vec<Row<'static>> {
    let shut = tab.folded(&key(title), false);
    let said = vec![
        Span::named(title, Role::Text),
        Span::gap(1),
        Span::sign(entries.len().to_string(), Role::Ghost),
    ];
    let target = Target::ResourceFold(key(title), shut);
    let fold = Fold::new(Look::Node(2, Role::Ghost), said, (target, !shut));
    fold.rows(0, || {
        entries.into_iter().map(|one| line(one, tags)).collect()
    })
}

/// `deploy  shop-api  2/2 ready`: its tag, its name, which opens its tab, what it says.
fn line(one: Entry, tags: usize) -> Row<'static> {
    let mut row = Row::of(vec![
        Span::gap(4),
        Span::sign(one.tag.clone(), Role::Ghost),
        Span::gap(tags - one.tag.len() + one.depth * 2),
    ]);
    let opens = one.open.clone().map(|link| Box::new(Opens::Object(link)));
    let copy = Target::ResourceCopy(one.name.clone(), opens);
    let name = match one.open.is_some() {
        true => Span::thin(one.name, Role::Accent).face(Face::Link),
        false => Span::thin(one.name, Role::Text),
    };
    row.push(name.on(copy).lit());
    if let Some((said, role)) = one.status {
        row.push(Span::gap(2)).push(Span::sign(said, role));
    }
    row.enter = one.open.map(|link| Target::ResourceOpen(Box::new(link)));
    row
}

fn key(title: &str) -> String {
    format!("relations/{title}")
}

fn entry(tag: &str, name: &str, status: Option<(String, Role)>, open: Option<Link>) -> Entry {
    Entry {
        depth: 0,
        tag: tag.to_string(),
        name: name.to_string(),
        status,
        open,
    }
}

/// Each owner from the top down.
fn owned(app: &AppState, tab: &Opened, object: &Described) -> Vec<Entry> {
    let owners = lineage(app, &tab.link, object);
    let mut out: Vec<Entry> = Vec::new();
    for (depth, (link, read)) in owners.iter().rev().enumerate() {
        let aside = read
            .as_ref()
            .and_then(|one| one.replicas)
            .map(|(ready, desired)| {
                let role = super::super::health::colour(groove_types::count_health(ready, desired));
                (format!("{ready}/{desired} ready"), role)
            });
        let tag = short(&link.kind.kind);
        out.push(Entry {
            depth,
            tag,
            name: link.name.clone(),
            status: aside,
            open: Some(link.clone()),
        });
    }
    out
}

/// `Deployment` reads `deploy`, as `kubectl` shortens it; anything else in lower case.
fn short(kind: &str) -> String {
    match kind {
        "Deployment" => "deploy".into(),
        "ReplicaSet" => "rs".into(),
        "StatefulSet" => "sts".into(),
        "DaemonSet" => "ds".into(),
        "CronJob" => "cj".into(),
        other => other.to_lowercase(),
    }
}

/// The object a pod's `uses` tag names.
fn uses_link(app: &AppState, from: &Link, tag: &str, name: &str) -> Option<Link> {
    let (kind, namespaced) = match tag {
        "sa" => ("ServiceAccount", true),
        "cm" => ("ConfigMap", true),
        "secret" => ("Secret", true),
        "pvc" => ("PersistentVolumeClaim", true),
        "node" => ("Node", false),
        _ => return None,
    };
    link_to(app, from, kind, name, namespaced)
}

fn link_to(app: &AppState, from: &Link, kind: &str, name: &str, namespaced: bool) -> Option<Link> {
    Some(Link {
        context: from.context.clone(),
        kind: app.cluster.store.served(&from.context, "", kind)?,
        namespace: from.namespace.clone().filter(|_| namespaced),
        name: name.to_string(),
    })
}

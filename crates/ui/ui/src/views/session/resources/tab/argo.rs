//! An Argo CD Application's sections: its last sync on its outcome's colour, its conditions, its summary.

use groove_types::{AppCondition, AppPart, Operation, Retry, SyncWindows, Timestamp};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::super::opened::Section;
use super::describe::Part;
use super::sections::{self, Fact, age};
use crate::views::grid::{Ground, Row, Span, tabled};

/// The operation on its colour, then the conditions where there are some.
pub(super) fn parts(app: &AppPart, now: Timestamp) -> Vec<Part<'static>> {
    let mut out = Vec::new();
    if let Some(operation) = &app.operation {
        let note = match operation.running() {
            true => "running",
            false => "last sync",
        };
        let mut part = Part::new(Section::Operation, operated(operation, now));
        (part.ground, part.whole) = (tint(app).map_or(Ground::Plain, Ground::Tint), true);
        out.push(part.note(note.into(), Role::Faint));
    }
    if !app.conditions.is_empty() {
        let rows = conditions(&app.conditions, now);
        out.push(Part::new(Section::Conditions, rows).count(app.conditions.len()));
    }
    out
}

/// The colour the operation stands on: red when it failed, blue while it runs.
pub(super) fn tint(app: &AppPart) -> Option<Role> {
    let operation = app.operation.as_ref()?;
    match () {
        _ if operation.failed() => Some(Role::Bad),
        _ if operation.running() => Some(Role::Working),
        _ => None,
    }
}

/// The operation's row, what it says, then each resource it could not apply.
fn operated(operation: &Operation, now: Timestamp) -> Vec<Row<'static>> {
    let mut first = Row::of(vec![Span::gap(2)]);
    first.spans.extend(stated(operation, now));
    let mut out = vec![first];
    if !operation.message.is_empty() {
        let said = Span::thin(operation.message.clone(), Role::Text);
        out.push(Row::of(vec![Span::gap(4), said]));
    }
    let broke = operation.failed.iter().map(|one| {
        let tag = match one.hook {
            true => format!("{} · hook", one.kind),
            false => one.kind.clone(),
        };
        vec![
            Span::icon(Mark::Unmet, Role::Bad),
            Span::sign(tag, Role::Ghost),
            Span::named(one.name.clone(), Role::Text),
            Span::thin(one.message.clone(), Role::Bad),
        ]
    });
    for cells in tabled(broke.collect()) {
        let mut row = Row::of(vec![Span::gap(4)]);
        row.spans.extend(cells);
        out.push(row);
    }
    out
}

/// `✗ Sync failed  to a1b2c3d · started 4m ago by auto-sync · 38s · retry 2`.
pub(super) fn stated(operation: &Operation, now: Timestamp) -> Vec<Span<'static>> {
    let (mark, said, role) = match operation.phase.as_str() {
        "Failed" => (Mark::Unmet, "Sync failed", Role::Bad),
        "Error" => (Mark::Unmet, "Sync error", Role::Bad),
        "Running" => (Mark::Busy, "Syncing", Role::Working),
        "Terminating" => (Mark::Busy, "Stopping", Role::Working),
        _ => (Mark::Met, "Synced", Role::Ok),
    };
    let mut about = Vec::new();
    if let Some(revision) = &operation.revision {
        about.push(format!("to {}", groove_types::short_sha(revision)));
    }
    if let Some(started) = operation.started {
        let by = match operation.by.is_empty() {
            true => String::new(),
            false => format!(" by {}", operation.by),
        };
        about.push(format!("started {} ago{by}", age(started, now)));
    }
    let ended = operation.finished.or(operation.running().then_some(now));
    if let (Some(started), Some(ended)) = (operation.started, ended) {
        about.push(age(started, ended));
    }
    if operation.retries > 0 {
        about.push(format!("retry {}", operation.retries));
    }
    vec![
        Span::icon(mark, role),
        Span::gap(1),
        Span::named(said, role),
        Span::gap(2),
        Span::thin(about.join(" · "), Role::Faint),
    ]
}

/// A condition: a warning in yellow, an error in red, what it says, and since when.
fn conditions(all: &[AppCondition], now: Timestamp) -> Vec<Row<'static>> {
    let cells = all.iter().map(|one| {
        let role = match one.kind.ends_with("Warning") {
            true => Role::Warn,
            false => Role::Bad,
        };
        vec![
            Span::named(one.kind.clone(), role),
            Span::thin(one.message.clone(), Role::Text),
        ]
    });
    let since = all.iter().map(|one| one.at.map(|at| age(at, now)));
    let rows = tabled(cells.collect()).into_iter().zip(since);
    rows.map(|(cells, since)| sections::ended(cells, since))
        .collect()
}

/// Where it syncs to and on which context, once the kubeconfig is `read`, and how.
pub(super) fn facts(app: &AppPart, context: Option<String>, read: bool) -> Vec<Fact> {
    let to = &app.destination;
    let cluster = to.name.clone().or(to.server.clone()).unwrap_or_default();
    let namespace = to.namespace.clone().unwrap_or_default();
    let context = match context {
        Some(name) => Some(Fact::new("context", name, Role::Text)),
        None if read => Some(Fact::new(
            "context",
            "none added in Groove".into(),
            Role::Warn,
        )),
        None => None,
    };
    let mut out = vec![
        Fact::new("project", app.project.clone(), Role::Text),
        Fact::new(
            "destination",
            format!("{cluster} · {namespace}"),
            Role::Text,
        ),
    ];
    out.extend(context);
    out
}

/// How it syncs: by itself or by hand, the options every sync applies, and how a failure retries.
pub(super) fn policy(
    app: &AppPart,
    windows: Option<&Result<SyncWindows, String>>,
) -> Part<'static> {
    let on = |set: bool| if set { "on" } else { "off" };
    let automated = match app.automated {
        Some((prune, heal)) => {
            let said = format!("on · prune {} · self-heal {}", on(prune), on(heal));
            Fact::new("automated", said, Role::Ok)
        }
        None => Fact::new("automated", "off: it syncs when asked".into(), Role::Muted),
    };
    let options = match app.options.is_empty() {
        true => Fact::new("options", "none".into(), Role::Muted),
        false => Fact::new("options", app.options.join(" · "), Role::Text),
    };
    let retry = match &app.retry {
        Some(retry) => Fact::new("retry", retried(retry), Role::Text),
        None => Fact::new("retry", "none".into(), Role::Muted),
    };
    let facts = vec![automated, options, retry, windowed(windows)];
    Part::new(Section::Policy, sections::facts(facts))
}

/// `shut · deny 0 22 * * * for 8h Europe/Paris, by hand passes, active`.
fn windowed(windows: Option<&Result<SyncWindows, String>>) -> Fact {
    let (said, role) = match windows {
        None => ("reading".to_string(), Role::Faint),
        Some(Err(why)) => (why.clone(), Role::Bad),
        Some(Ok(read)) if read.assigned.is_empty() => ("none".to_string(), Role::Muted),
        Some(Ok(read)) => {
            let each = read.assigned.iter().map(|one| {
                let mut said = format!("{} {} for {}", one.kind, one.schedule, one.duration);
                if !one.time_zone.is_empty() {
                    said.push_str(&format!(" {}", one.time_zone));
                }
                if one.manual {
                    said.push_str(", by hand passes");
                }
                if read.active.contains(one) {
                    said.push_str(", active");
                }
                said
            });
            let each: Vec<String> = each.collect();
            match read.can_sync {
                true => (format!("open · {}", each.join(" · ")), Role::Ok),
                false => (format!("shut · {}", each.join(" · ")), Role::Warn),
            }
        }
    };
    Fact::new("windows", said, role)
}

/// `5 times · 5s backoff ×2 up to 3m`.
fn retried(retry: &Retry) -> String {
    let mut said = vec![match retry.limit {
        limit if limit < 0 => "without end".to_string(),
        1 => "once".to_string(),
        limit => format!("{limit} times"),
    }];
    if let Some(backoff) = &retry.backoff {
        let factor = retry
            .factor
            .map(|one| format!(" ×{one}"))
            .unwrap_or_default();
        let max = retry
            .max
            .as_ref()
            .map(|one| format!(" up to {one}"))
            .unwrap_or_default();
        said.push(format!("{backoff} backoff{factor}{max}"));
    }
    said.join(" · ")
}

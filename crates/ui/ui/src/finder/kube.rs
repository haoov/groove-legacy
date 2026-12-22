//! `? ns` and `? kind`: contexts, namespaces and kinds, from what the Kubernetes tab holds.

use groove_controllers::{AppState, Command, cluster};

use super::{Hit, Source};
use crate::hit::Picks;
use crate::views::session::resources::{ScopeLine, Scoping, contexts, scope_lines};

fn scoping(which: Picks, query: &str) -> Scoping {
    let mut scoping = Scoping::new(which);
    scoping.query.set(query);
    scoping
}

/// Every context Settings knows, in its order, held or not; then any held that it no longer knows.
pub(super) fn context_lines(app: &AppState, query: &str) -> Vec<ScopeLine> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let held = contexts(open);
    let known: Vec<&str> = app
        .config
        .clusters()
        .iter()
        .map(|one| one.context.as_str())
        .collect();
    let gone = held.iter().filter(|one| !known.contains(one)).copied();
    let all = known.iter().copied().chain(gone);
    let line = |context: &str| match held.contains(&context) {
        true => ScopeLine::Held(context.to_string()),
        false => ScopeLine::Known(context.to_string()),
    };
    let hit = |one: &&str| query.is_empty() || groove_types::fuzzy(one, query);
    all.filter(hit).map(line).collect()
}

/// Every held `context/namespace`, ranked by `query`; the ones picked lately first while nothing is typed.
pub(super) fn namespace_lines(app: &AppState, query: &str, recent: &[String]) -> Vec<ScopeLine> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let all = scope_lines(app, open, &scoping(Picks::Namespaces, query));
    let pair = |line: &ScopeLine| matches!(line, ScopeLine::Namespace(_));
    let mine: Vec<ScopeLine> = all.into_iter().filter(pair).collect();
    let lately = |line: &ScopeLine| query.is_empty() && recent.contains(&line.label());
    let (picked, rest): (Vec<ScopeLine>, Vec<ScopeLine>) = mine.into_iter().partition(lately);
    if picked.is_empty() {
        return rest;
    }
    let head = |word: &str| ScopeLine::Heading(word.to_string());
    let mut out = vec![head("recent")];
    out.extend(picked);
    out.push(head("all"));
    out.extend(rest);
    out
}

/// Every kind the session's contexts serve, its short names and group in its label.
pub(super) fn kinds(app: &AppState) -> Vec<Hit> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let choices = crate::palette::kind_choices(app, open).into_iter();
    choices
        .map(|(label, value)| Hit {
            key: value,
            label,
            status: None,
            note: String::new(),
            line: None,
            session: None,
            hue: None,
        })
        .collect()
}

/// What `ns` and `kind` read first: each held cluster's namespaces, the kinds unknown.
pub(super) fn asked(app: &AppState, source: Source) -> Vec<Command> {
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let store = &app.cluster.store;
    let held = contexts(open).into_iter();
    match source {
        Source::Cluster => held
            .map(|context| cluster::Command::ListNamespaces {
                context: context.to_string(),
            })
            .map(Command::Cluster)
            .collect(),
        Source::Kinds => held
            .filter(|one| store.kinds(one).is_none() && !store.discovering(one))
            .map(|context| cluster::Command::Discover {
                context: context.to_string(),
                again: false,
            })
            .map(Command::Cluster)
            .collect(),
        _ => Vec::new(),
    }
}

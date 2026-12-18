//! Settings › Clusters: the contexts Groove knows as a table, then the ones the kubeconfig adds.

use groove_controllers::AppState;
use groove_types::{ClusterChange, ClusterConfig, KubeContext, Login};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::grid::{INSET, named};
use crate::hit::Target;
use crate::views::grid::{Field, Itemed, Row, Span, Table, key_of};

/// A block of items and its key.
type Block = (u64, Itemed<'static>);

/// A table row's context name, target and cells.
type Cells = (String, Target, Vec<Span<'static>>);

pub(super) fn blocks(app: &AppState, cols: usize) -> Vec<Block> {
    let added = app.config.clusters();
    let found = app.cluster.found.as_deref().unwrap_or_default();
    let rest: Vec<&KubeContext> = found
        .iter()
        .filter(|one| app.config.cluster(&one.name).is_none())
        .collect();
    let mut contexts = vec![(key_of("title"), vec![named("Contexts".into())])];
    match added.is_empty() {
        true => contexts.push(quiet("none added yet: add one from your kubeconfig below")),
        false => contexts.extend(known(app, added, cols)),
    }
    let mut others = vec![(
        key_of("title"),
        vec![named("In your kubeconfig, not added".into())],
    )];
    match (&*app.cluster.found, &app.cluster.unread, rest.is_empty()) {
        (None, Some(why), _) => {
            others.push(quiet(&format!("could not read the kubeconfig: {why}")))
        }
        (None, None, _) => others.push(quiet("reading the kubeconfig…")),
        (Some(_), _, true) => others.push(quiet("every context is added")),
        (Some(_), _, false) => others.extend(unknown(&rest, cols)),
    }
    for rows in [&mut contexts, &mut others] {
        rows.push((key_of("end"), vec![Row::blank()]));
    }
    vec![(key_of("contexts"), contexts), (key_of("others"), others)]
}

fn quiet(said: &str) -> (u64, Vec<Row<'static>>) {
    let mut row = Row::blank();
    row.to(INSET);
    row.push(Span::thin(said.to_string(), Role::Ghost));
    (key_of("quiet"), vec![row])
}

/// The header, then a row of `cells` each under its context's name, `fill` taking the room left.
fn table(labels: &[&str], cells: Vec<Cells>, (fill, cols): (usize, usize)) -> Itemed<'static> {
    let mut widest = vec![0; labels.len()];
    for (_, _, row) in &cells {
        for (at, cell) in row.iter().enumerate() {
            widest[at] = widest[at].max(cell.width());
        }
    }
    let labels: Vec<String> = labels.iter().map(|one| one.to_uppercase()).collect();
    let table = Table::fitted((labels.clone(), widest), (fill, None), (INSET, cols));
    let head = labels.into_iter().map(|one| Span::named(one, Role::Faint));
    let mut out = vec![(key_of("head"), vec![table.row(head.collect())])];
    for (name, target, row) in cells {
        let mut row = table.row(row);
        row.target = Some(target);
        out.push((key_of(("context", name)), vec![row]));
    }
    out
}

/// One row an added context: its hue and name, its switches, its metrics, its login, its removal.
fn known(app: &AppState, added: &[ClusterConfig], cols: usize) -> Itemed<'static> {
    let labels = [
        "",
        "context",
        "read-only",
        "argo hub",
        "metrics",
        "",
        "login",
        "",
    ];
    let cells = added.iter().map(|one| {
        let target = Target::ClusterRow(one.context.clone());
        (one.context.clone(), target, context(app, one))
    });
    table(&labels, cells.collect(), (6, cols))
}

fn context(app: &AppState, one: &ClusterConfig) -> Vec<Span<'static>> {
    let name = one.context.clone();
    let switch = |on, change| Field::switch(on, Target::ClusterSet(name.clone(), change)).cell();
    let (said, role) = login(app, &one.context);
    let hue = Role::Hue(one.hue);
    let [metrics, access] = super::metrics::cells(app, one);
    vec![
        Span::icon(Mark::Context, hue).on(Target::ClusterHue(name.clone())),
        Span::named(name.clone(), hue),
        switch(one.read_only, ClusterChange::ReadOnly(!one.read_only)),
        switch(one.argo_hub, ClusterChange::ArgoHub(!one.argo_hub)),
        metrics,
        access,
        Span::thin(said, role),
        Field::act("remove", Target::ClusterRemove(name)).cell(),
    ]
}

/// What the last check found; a refusal is fixed from a terminal, never from here.
fn login(app: &AppState, context: &str) -> (String, Role) {
    if app.cluster.checking(context) {
        return ("checking…".into(), Role::Working);
    }
    match app.cluster.login(context) {
        None => ("not checked".into(), Role::Muted),
        Some(Login::SignedIn { version }) => (format!("signed in · {version}"), Role::Ok),
        Some(Login::Refused(_)) => (
            "sign-in refused · log in from a terminal".into(),
            Role::Attention,
        ),
        Some(Login::Unreachable(_)) => ("unreachable".into(), Role::Bad),
        Some(Login::Failed(why)) => (why.clone(), Role::Bad),
    }
}

/// One row a context the kubeconfig names that Groove does not know yet.
fn unknown(rest: &[&KubeContext], cols: usize) -> Itemed<'static> {
    let row = |one: &&KubeContext| {
        let add = Target::ClusterAdd(one.name.clone());
        let cells = vec![
            Span::thin(one.name.clone(), Role::Text),
            Span::thin(one.server.clone().unwrap_or_default(), Role::Muted),
            Field::act("add", add).cell(),
        ];
        (
            one.name.clone(),
            Target::ClusterRow(one.name.clone()),
            cells,
        )
    };
    table(
        &["context", "server", ""],
        rest.iter().map(row).collect(),
        (1, cols),
    )
}

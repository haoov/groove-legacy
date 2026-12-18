//! An Application's resources on rows: by kind under counted rules, what is notable first.

use std::collections::BTreeMap;

use groove_controllers::AppState;
use groove_types::{AppPart, AppResource, SyncedResource, health_of};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::super::health::status_colour;
use super::super::opened::{Link, Opened};
use super::super::{ArgoUi, Filter, Write};
use super::filters::{self, Held};
use super::stages::Step;
use super::{destined, syncing};
use crate::columns::Widths;
use crate::hit::Target;
use crate::views::grid::table::by_label;
use crate::views::grid::{Fold, Itemed, Look, Row, Span, Table, key_of, whole};
use crate::{Asking, Ui};

/// The pinned block's key.
pub(super) const HEAD: u64 = 0x4845_4144;

/// The items every kind and stage holds besides its rows: its rule, its closing blank, the filters.
pub(super) const RULE: u64 = 0x5255_4c45;
pub(super) const BLANK: u64 = 0x424c_414e;
const STRIP: u64 = 0x5354_5249;

const LABELS: [&str; 6] = ["SYNC", "NAME", "NAMESPACE", "HEALTH", "WAVE", "STATUS"];

/// The resources of one kind that the filter keeps.
struct Mode<'a> {
    kind: &'a str,
    rows: Vec<&'a AppResource>,
}

/// What lays a kind's rows out: the filter and the columns.
struct Laying<'a> {
    app: &'a AppState,
    held: Held<'a>,
    tab: &'a Opened,
    filter: Filter,
    table: Table,
    cols: usize,
    context: Option<String>,
}

/// The pinned block, its filters then its header; then the resources or the sync under it.
pub(super) fn blocks<'a>(
    app: &'a AppState,
    (ui, tab): (&'a Ui, &'a Opened),
    cols: usize,
) -> Vec<(u64, Itemed<'a>)> {
    let Some((held, _)) = filters::read(app, tab) else {
        return Vec::new();
    };
    let filter = tab.argo.filter(held.0, held.1);
    let dragged = Some(&*ui.session.resources.tab_widths);
    let context = destined::context(app, &tab.link.context, &held.0.destination);
    let mut out = match filter {
        Filter::Syncing => {
            let opens = |step: &Step| stepped(app, (held.0, context.as_deref()), step);
            syncing::blocks((tab, held.0), cols, (dragged, &opens))
        }
        _ => {
            let laying = Laying {
                table: Table::default(),
                app,
                held,
                tab,
                filter,
                cols,
                context,
            };
            kinds(laying, dragged)
        }
    };
    if let (Some(strip), Some(head)) = (filters::strip(app, tab), out.first_mut()) {
        head.1.insert(0, (STRIP, vec![strip]));
    }
    out
}

/// The header, then a block a kind: its rule, its rows unless folded, a blank.
fn kinds<'a>(mut laying: Laying<'a>, dragged: Option<&Widths>) -> Vec<(u64, Itemed<'a>)> {
    let (held, tab) = (laying.held, laying.tab);
    let mut groups = groups(held, (laying.filter, &tab.argo));
    for group in &mut groups {
        order(&mut group.rows, tab, |one, column| key(held, one, column));
    }
    let all = groups.iter().flat_map(|group| &group.rows);
    let cells: Vec<Vec<Span>> = all.map(|one| resource(held, one)).collect();
    let table = Table::over(&LABELS, &cells, (dragged, 2, laying.cols));
    let mut out = vec![(HEAD, whole(vec![header(&table, tab)]))];
    if groups.is_empty() {
        let said = format!("no resource {}", laying.filter.label());
        let said = Row::of(vec![Span::gap(2), Span::thin(said, Role::Faint)]);
        out.push((0, whole(vec![said])));
    }
    laying.table = table;
    let mut cells = cells.into_iter();
    for group in &groups {
        let said = cells.by_ref().take(group.rows.len()).collect();
        out.push(kind(&laying, group, said));
    }
    out
}

/// A kind's counted rule, then its rows unless it is folded, then a blank.
fn kind<'a>(laying: &Laying<'a>, group: &Mode<'a>, cells: Vec<Vec<Span<'a>>>) -> (u64, Itemed<'a>) {
    let quiet = laying.filter == Filter::All && quiet(laying.held, group);
    let open = !laying.tab.folded(group.kind, quiet);
    let target = Target::ResourceFold(group.kind.to_string(), !open);
    let fold = Fold::new(
        Look::Rule(Role::Ghost),
        said(laying.held, group),
        (target, open),
    );
    let body = || {
        let rows = group.rows.iter().zip(cells);
        let item =
            |one: (&&'a AppResource, _)| (key_of(drifted(one.0)), vec![drifting(laying, one)]);
        rows.map(item).collect()
    };
    let mut items = fold.items((laying.cols, RULE), body);
    items.push((BLANK, vec![Row::blank()]));
    (key_of(group.kind), items)
}

/// A resource's row: what a click opens, `s` where it drifts.
fn drifting<'a>(laying: &Laying<'a>, (one, said): (&&'a AppResource, Vec<Span<'a>>)) -> Row<'a> {
    let mut row = laying.table.row(said);
    let link = destined::link(laying.app, laying.context.as_deref(), one);
    row.target = opens(laying.filter, one, link);
    row.enter = row.target.clone();
    let path = drifted(one);
    if one.out_of_sync() || one.prune {
        row.acts.push(('s', Target::ResourceSyncOne(path)));
    }
    row
}

/// The object a step of the sync opens, when the Application lists it.
fn stepped(
    app: &AppState,
    (part, context): (&AppPart, Option<&str>),
    step: &Step,
) -> Option<Target> {
    let mut all = part.resources.iter();
    let one = all.find(|one| one.kind == step.kind && one.name == step.name)?;
    let link = destined::link(app, context, one)?;
    Some(Target::ResourceOpen(Box::new(link)))
}

/// The resource a sync alone is asked for, by its sync.
pub(super) fn asked(ui: &Ui) -> Option<Target> {
    let Some(Asking::Row(written)) = ui.asking() else {
        return None;
    };
    let one = written.resources.first()?;
    let synced = matches!(written.write, Write::Sync { .. });
    let path = groove_types::drift_path(&one.kind, one.namespace.as_deref(), &one.name);
    synced.then_some(Target::ResourceSyncOne(path))
}

fn drifted(one: &AppResource) -> String {
    groove_types::drift_path(&one.kind, one.namespace.as_deref(), &one.name)
}

/// Out of sync, a row opens its drift in the diff; else its object, when its context is known.
fn opens(filter: Filter, one: &AppResource, link: Option<Link>) -> Option<Target> {
    let link = link.map(Box::new);
    if filter != Filter::OutOfSync {
        return link.map(Target::ResourceOpen);
    }
    Some(Target::ResourceDrift(drifted(one), link))
}

fn groups<'a>((part, health): Held<'a>, (filter, argo): (Filter, &ArgoUi)) -> Vec<Mode<'a>> {
    let mut by: BTreeMap<&str, Vec<&AppResource>> = BTreeMap::new();
    let kept = |one: &&AppResource| filter.holds(health, one) && argo.found(one);
    for one in part.resources.iter().filter(kept) {
        by.entry(&one.kind).or_default().push(one);
    }
    let first = |one: &&AppResource| (!part.notable(one, health), one.name.clone());
    let mut out: Vec<Mode> = by
        .into_iter()
        .map(|(kind, mut rows)| {
            rows.sort_by_key(first);
            Mode { kind, rows }
        })
        .collect();
    out.sort_by_key(|group| quiet((part, health), group));
    out
}

fn quiet((part, health): Held, group: &Mode) -> bool {
    !group.rows.iter().any(|one| part.notable(one, health))
}

/// `DEPLOYMENT · 2  1 out of sync · 1 degraded`, each count in its colour.
fn said<'a>((part, health): Held, group: &Mode<'a>) -> Vec<Span<'a>> {
    let rows = &group.rows;
    let count = |test: &dyn Fn(&AppResource) -> bool| rows.iter().filter(|one| test(one)).count();
    let health = |word: &'static str| move |one: &AppResource| health_of(health, one) == word;
    let counted = [
        (count(&AppResource::out_of_sync), "out of sync", Role::Warn),
        (count(&|one| one.prune), "to prune", Role::Warn),
        (
            count(&|one| part.result(one).is_some_and(SyncedResource::broke)),
            "failed",
            Role::Bad,
        ),
        (count(&health("Degraded")), "degraded", Role::Bad),
        (count(&health("Progressing")), "progressing", Role::Working),
    ];
    let mut out = vec![
        Span::named(group.kind.to_uppercase(), Role::Text),
        Span::thin(format!(" · {}", rows.len()), Role::Faint),
    ];
    for (at, (count, word, role)) in counted.into_iter().filter(|one| one.0 > 0).enumerate() {
        out.push(match at {
            0 => Span::gap(2),
            _ => Span::sign(" · ", Role::Ghost),
        });
        out.push(Span::thin(format!("{count} {word}"), role));
    }
    out
}

/// What the resource says: waiting to be pruned, else its last sync's message.
fn status<'a>(part: &'a AppPart, one: &AppResource) -> (&'a str, Role) {
    match part.result(one) {
        _ if one.prune => ("to prune", Role::Warn),
        Some(done) if done.broke() => (done.message.as_str(), Role::Bad),
        Some(done) => (done.message.as_str(), Role::Muted),
        None => ("", Role::Muted),
    }
}

fn resource<'a>((part, health): Held<'a>, one: &'a AppResource) -> Vec<Span<'a>> {
    let (message, role) = status(part, one);
    let said = health_of(health, one);
    let health = match said.is_empty() {
        true => Span::thin("–", Role::Ghost),
        false => Span::thin(said, status_colour(said)),
    };
    vec![
        synced(one),
        Span::named(one.name.as_str(), Role::Text),
        Span::thin(one.namespace.as_deref().unwrap_or_default(), Role::Faint),
        health,
        Span::thin(one.wave.to_string(), Role::Faint),
        Span::thin(message, role),
    ]
}

/// What a column sorts a resource by; a wave by its number.
fn key((part, health): Held, one: &AppResource, column: &str) -> String {
    match column {
        "SYNC" => one.sync.clone(),
        "NAMESPACE" => one.namespace.clone().unwrap_or_default(),
        "HEALTH" => health_of(health, one).to_string(),
        "WAVE" => format!("{:020}", i128::from(one.wave) - i128::from(i64::MIN)),
        "STATUS" => status(part, one).0.to_string(),
        _ => one.name.clone(),
    }
}

fn synced(one: &AppResource) -> Span<'static> {
    match () {
        _ if one.hook => Span::thin("hook", Role::Faint),
        _ if !one.out_of_sync() => Span::icon(Mark::Met, Role::Ok),
        _ if one.sync == "OutOfSync" => Span::icon(Mark::Modified, Role::Warn),
        _ => Span::thin("?", Role::Ghost),
    }
}

/// The header over a tab's table, its sort lit.
pub(super) fn header(table: &Table, tab: &Opened) -> Row<'static> {
    let sorted = tab.sort.as_ref();
    let sort = sorted.and_then(|(label, down)| Some((table.at(label)?, *down)));
    table.header(sort, &by_label)
}

/// The order a column picks, rows of one group compared by `key`.
pub(super) fn order<R>(rows: &mut [R], tab: &Opened, key: impl Fn(&R, &str) -> String) {
    let Some((label, descending)) = &*tab.sort else {
        return;
    };
    rows.sort_by(|a, b| {
        let order = key(a, label).cmp(&key(b, label));
        if *descending { order.reverse() } else { order }
    });
}

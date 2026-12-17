//! An Application's sync: each source on a row that folds, then its target and synced commits.

use groove_controllers::cluster_service::Revised;
use groove_controllers::{AppState, Command, cluster};
use groove_types::{AppPart, AppSource, RevisionMeta, Timestamp};
use groove_ui_kit::base::style::Role;

use super::super::opened::{Link, Opened, Opens, Section};
use super::describe::Part;
use super::sections::age;
use crate::hit::Target;
use crate::views::grid::{Face, Fold, Ground, Row, Span, tabled};

/// The section, titled by the sync: `OUT OF SYNC · 3 resources · target moved` on the warning.
pub(super) fn part(
    app: &AppState,
    tab: &Opened,
    (part, now): (&AppPart, Timestamp),
) -> Part<'static> {
    let (state, role) = match part.sync.as_str() {
        "OutOfSync" => ("OUT OF SYNC".to_string(), Role::Warn),
        "" => ("SYNC UNKNOWN".to_string(), Role::Faint),
        other => (other.to_uppercase(), Role::Faint),
    };
    let mut said = Vec::new();
    let differ = part
        .resources
        .iter()
        .filter(|one| one.out_of_sync())
        .count();
    if differ > 0 {
        let s = if differ == 1 { "" } else { "s" };
        said.push(format!("{differ} resource{s}"));
    }
    let moved = |one: &AppSource| one.compared.is_some() && one.compared != one.synced;
    if part.sources.iter().any(moved) {
        said.push("target moved".into());
    }
    let mut out = Part::new(Section::Sync, rows(app, tab, (part, now)));
    out.said = vec![Span::named(state, role)];
    if !said.is_empty() {
        out.said
            .push(Span::thin(format!(" · {}", said.join(" · ")), role));
    }
    if role == Role::Warn {
        out.ground = Ground::Tint(Role::Warn);
    }
    out
}

/// The header, then each source and its revisions, the revisions' cells set in columns.
fn rows(app: &AppState, tab: &Opened, (part, now): (&AppPart, Timestamp)) -> Vec<Row<'static>> {
    let mut lines = lines(app, tab, (part, now));
    let header = ["", "REVISION", "AUTHOR", "WHEN", "MESSAGE"];
    let mut cells = vec![header.map(|one| Span::sign(one, Role::Faint)).to_vec()];
    let revisions = lines.iter_mut().filter(|(revision, _)| *revision);
    let mut rows: Vec<&mut Row<'static>> = revisions.map(|(_, row)| row).collect();
    cells.extend(rows.iter_mut().map(|row| std::mem::take(&mut row.spans)));
    let mut set = tabled(cells)
        .into_iter()
        .map(|cells| [vec![Span::gap(4)], cells].concat());
    let header = Row::of(set.next().unwrap_or_default());
    for (row, cells) in rows.into_iter().zip(set) {
        row.spans = cells;
    }
    let mut out = vec![header];
    out.extend(lines.into_iter().map(|(_, row)| row));
    out
}

/// Each source's row, then its revisions' unless it is folded; `true` for a revision.
fn lines(
    app: &AppState,
    tab: &Opened,
    (part, now): (&AppPart, Timestamp),
) -> Vec<(bool, Row<'static>)> {
    let mut out = Vec::new();
    for (at, one) in part.sources.iter().enumerate() {
        let shut = tab.folded(&key(at), false);
        let fold = Fold {
            target: Target::ResourceFold(key(at), shut),
            head: (0, 0),
        };
        out.push((false, source(one, at, &fold)));
        if shut {
            continue;
        }
        let stands = stands(one);
        let behind = stands.len() > 1;
        for (at_row, (tag, role, revision)) in stands.into_iter().enumerate() {
            let revised = revised(&tab.link, part, at, revision);
            let read = match app.cluster.store.revisions.get(&revised) {
                Some(Ok(meta)) if one.git() => Read::Meta(meta),
                Some(Err(why)) if one.git() => Read::Failed(why),
                _ => Read::None,
            };
            let opens = opens(one, revision);
            let mut row = Row::blank();
            row.enter = opens
                .clone()
                .map(|one| Target::ResourceFollow(Box::new(one)));
            let behind = behind && at_row > 0;
            row.spans = cells((tag, role, revision), opens, (&read, behind), now);
            row.fold = Some(fold.clone());
            out.push((true, row));
        }
    }
    out
}

enum Read<'a> {
    /// A chart version, or a commit not read yet.
    None,
    Meta(&'a RevisionMeta),
    Failed(&'a String),
}

/// A revision's cells: its tag, its short sha that links to its diff, and what Argo CD said of it.
fn cells(
    (tag, role, revision): (&'static str, Role, &str),
    opens: Option<Opens>,
    (read, behind): (&Read, bool),
    now: Timestamp,
) -> Vec<Span<'static>> {
    let shown = groove_types::short_sha(revision);
    let sha = match (opens.is_some(), behind) {
        (true, _) => Span::thin(shown, Role::Accent).face(Face::Link),
        (false, true) => Span::thin(shown, Role::Muted),
        (false, false) => Span::thin(shown, Role::Text),
    };
    let copy = Target::ResourceCopy(revision.to_string(), opens.map(Box::new));
    let mut out = vec![Span::sign(tag, role).face(Face::Named), sha.on(copy).lit()];
    let words = match read {
        Read::None => return out,
        Read::Failed(why) => return [out, vec![Span::sign((*why).clone(), Role::Bad)]].concat(),
        Read::Meta(meta) => meta,
    };
    let when = words.date.map(|at| format!("{} ago", age(at, now)));
    let said = if behind { Role::Muted } else { Role::Text };
    out.extend([
        Span::sign(words.author.clone(), Role::Muted),
        Span::sign(when.unwrap_or_default(), Role::Ghost),
        Span::sign(words.message.clone(), said),
    ]);
    out
}

/// `▾ SOURCE 1  git  gitlab.com/deploy  main · envs/acc`; a click on its name folds it.
fn source(one: &AppSource, at: usize, fold: &Fold) -> Row<'static> {
    let kind = match &one.chart {
        Some(chart) => format!("chart {chart}"),
        None => "git".into(),
    };
    let opens = one.git().then(|| Opens::Repo {
        repo: one.repo.clone(),
        target: one.target.clone(),
    });
    let mut details = vec![one.target.clone()];
    details.extend(one.path.clone());
    if !one.values.is_empty() {
        details.push(format!("values {}", one.values.join(", ")));
    }
    let address = match opens.is_some() {
        true => Span::thin(bare(&one.repo), Role::Accent).face(Face::Link),
        false => Span::thin(bare(&one.repo), Role::Text),
    };
    let copy = Target::ResourceCopy(bare(&one.repo), opens.map(Box::new));
    let folds = fold.target.clone();
    let shut = matches!(&folds, Target::ResourceFold(_, true));
    let mut row = Row::of(vec![
        Span::gap(2),
        Span::folded(!shut, Role::Faint).on(folds.clone()),
        Span::gap(1),
        Span::named(format!("SOURCE {}", at + 1), Role::Text).on(folds),
        Span::gap(2),
        Span::sign(kind, Role::Faint),
        Span::gap(2),
        address.on(copy).lit(),
        Span::gap(2),
        Span::sign(details.join(" · "), Role::Faint),
    ]);
    row.fold = Some(fold.clone());
    row
}

/// The commits the sources stand at, each read once from Argo CD.
pub(super) fn asks(app: &AppState, link: &Link, part: &AppPart) -> Vec<Command> {
    let mut out = Vec::new();
    for (at, one) in part.sources.iter().enumerate().filter(|(_, one)| one.git()) {
        for (_, _, revision) in stands(one) {
            let revised = revised(link, part, at, revision);
            if groove_types::is_sha(revision) && !app.cluster.store.revisions.asked(&revised) {
                let revised = Box::new(revised);
                out.push(Command::Cluster(cluster::Command::ArgoRevision { revised }));
            }
        }
    }
    out
}

/// The target when it moved past the last sync, then the last sync; one line when they agree.
fn stands(one: &AppSource) -> Vec<(&'static str, Role, &str)> {
    let synced = one.synced.as_deref();
    let compared = one.compared.as_deref();
    match (compared, synced) {
        (Some(to), Some(at)) if to != at => {
            vec![("TARGET", Role::Warn, to), ("SYNCED", Role::Ok, at)]
        }
        (_, Some(at)) => vec![("SYNCED", Role::Ok, at)],
        (Some(to), None) => vec![("TARGET · NEVER SYNCED", Role::Warn, to)],
        (None, None) => Vec::new(),
    }
}

fn revised(link: &Link, part: &AppPart, at: usize, revision: &str) -> Revised {
    let namespace = link.namespace.clone().unwrap_or_default();
    let app = (link.context.clone(), namespace, link.name.clone());
    let source = (part.sources.len() > 1).then_some(at);
    (app, source, revision.to_string())
}

fn key(at: usize) -> String {
    format!("sync/source-{at}")
}

/// A git commit opens its diff in the session; a chart version opens nothing.
fn opens(one: &AppSource, revision: &str) -> Option<Opens> {
    let commit = one.git() && groove_types::is_sha(revision);
    commit.then(|| Opens::Revision {
        repo: one.repo.clone(),
        target: one.target.clone(),
        sha: revision.to_string(),
    })
}

/// A repository's address without its scheme, its credentials and `.git`.
fn bare(repo: &str) -> String {
    let path = repo.split_once("://").map_or(repo, |(_, rest)| rest);
    let host = path.find('/').unwrap_or(path.len());
    let path = match path[..host].rfind('@') {
        Some(at) => &path[at + 1..],
        None => path,
    };
    path.trim_end_matches(".git").to_string()
}

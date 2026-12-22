//! The worktree as a tree: the directories standing open, and the files under them.

use std::collections::{BTreeSet, HashMap};

use groove_controllers::AppState;
use groove_types::FileDiff;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::reads_as;
use super::rows::status_role;
use super::walked::Tree;
use crate::Ui;
use crate::grid::{Face, Fold, Ground, Look, Row as Line, Span};
use crate::hit::Target;
use crate::views::session::NameFor;
use crate::views::session::agent_pane::parts::changes;
use crate::views::session::aside::rows::{INDENT, faults};

/// One row of the tree: a directory to open, or a file to read.
pub(crate) struct Row<'a> {
    pub depth: usize,
    pub path: String,
    pub name: String,
    pub dir: bool,
    /// The changed file it is, when the diff holds one for it.
    pub file: Option<&'a FileDiff>,
}

/// The rows the open directories leave, and the row a new path is being named in.
pub(crate) fn rows<'a>(
    (paths, stamp): (&[FileDiff], u64),
    changed: &[&'a FileDiff],
    ui: &Ui,
) -> Vec<Row<'a>> {
    let tree = ui.session.kept.walked.of(paths, stamp);
    let changed: HashMap<&str, &'a FileDiff> = changed
        .iter()
        .map(|one| (one.path.as_str(), *one))
        .collect();
    let mut out = Vec::new();
    walk(&tree, "", 0, &ui.session.opened, &changed, &mut out);
    if let Some(naming) = ui
        .session
        .naming
        .as_ref()
        .filter(|one| matches!(one.asked, NameFor::File | NameFor::Folder))
    {
        let (at, depth) = under(&out, &naming.at);
        out.insert(
            at,
            Row {
                depth,
                path: String::new(),
                name: String::new(),
                dir: naming.asked == NameFor::Folder,
                file: None,
            },
        );
    }
    out
}

/// Where a new path's row goes: just inside the directory it belongs to.
fn under(rows: &[Row<'_>], dir: &str) -> (usize, usize) {
    if dir.is_empty() {
        return (0, 0);
    }
    match rows.iter().position(|one| one.dir && one.path == dir) {
        Some(at) => (at + 1, rows[at].depth + 1),
        None => (0, 0),
    }
}

/// One directory's own rows, then the rows of every directory open inside it.
fn walk<'a>(
    tree: &Tree,
    dir: &str,
    depth: usize,
    opened: &BTreeSet<String>,
    changed: &HashMap<&str, &'a FileDiff>,
    out: &mut Vec<Row<'a>>,
) {
    let Some(node) = tree.get(dir) else {
        return;
    };
    for path in &node.dirs {
        out.push(Row {
            depth,
            path: path.clone(),
            name: crate::views::name_of(path).to_string(),
            dir: true,
            file: None,
        });
        if opened.contains(path) {
            walk(tree, path, depth + 1, opened, changed, out);
        }
    }
    for path in &node.files {
        out.push(Row {
            depth,
            path: path.clone(),
            name: crate::views::name_of(path).to_string(),
            dir: false,
            file: changed.get(path.as_str()).copied(),
        });
    }
}

/// The tree's row on the grid: the name being typed, a directory that folds, or a file.
pub(crate) fn row<'r>(app: &AppState, ui: &Ui, held: &Row<'_>, cols: usize) -> Line<'r> {
    let at = held.depth * INDENT;
    if held.path.is_empty() || renaming(ui, held) {
        return naming(ui, at);
    }
    match (held.dir, held.file) {
        (true, _) => {
            let open = ui.session.opened.contains(&held.path);
            let said = vec![Span::named(held.name.clone(), Role::Muted)];
            let target = Target::Dir(held.path.clone());
            Fold::new(Look::Node(at, Role::Faint), said, (target, open)).head(cols)
        }
        (false, Some(file)) => entry(app, file, at),
        (false, None) => {
            let mut row = Line::blank();
            row.to(at + 2)
                .push(Span::named(held.name.clone(), Role::Text));
            row.target = Some(Target::File(held.path.clone()));
            row
        }
    }
}

/// Whether this row is the one whose name is being typed over.
fn renaming(ui: &Ui, held: &Row<'_>) -> bool {
    ui.session.naming.as_ref().is_some_and(|naming| {
        matches!(naming.asked, NameFor::Rename | NameFor::Copy) && naming.at == held.path
    })
}

/// The name being typed, in the row's own place, its caret where it stands.
fn naming<'r>(ui: &Ui, at: usize) -> Line<'r> {
    let mut row = Line::blank();
    let Some(naming) = ui.session.naming.as_ref() else {
        return row;
    };
    let from = at + 2;
    row.to(from);
    row.push(Span::thin(naming.field.text().to_string(), Role::Text).face(Face::Code));
    row.caret = Some(from + naming.field.before().chars().count());
    row.block = naming.field.normal();
    row.ground = Ground::Well;
    row
}

/// A changed file: its git letter, its name; its faults, its note and its counts at the end.
fn entry<'r>(app: &AppState, file: &FileDiff, at: usize) -> Line<'r> {
    let mut row = Line::blank();
    row.to(at);
    let letter = file.status.letter().to_string();
    row.push(Span::sign(letter, status_role(file.status)));
    row.to(at + 2);
    row.push(Span::named(reads_as(&file.path).0, Role::Text));
    let tally = crate::views::session::diff::faults::tally(app, &file.path);
    row.end = tally.map(faults).unwrap_or_default();
    if super::noted(app, &file.path) {
        row.end
            .extend([Span::icon(Mark::Note, Role::Faint), Span::gap(1)]);
    }
    row.end.extend(changes((file.added, file.deleted)));
    row.target = Some(Target::File(file.path.clone()));
    row
}

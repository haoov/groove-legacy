//! The changed files on the sidebar's grid: a tree of folding directories, or flat.

use groove_controllers::AppState;
use groove_types::FileDiff;
use groove_ui_kit::base::style::Role;

use super::tree::{self, Kind, Line};
use crate::Ui;
use crate::grid::{Fold, Folding, Ink, Itemed, Look, Out, Row, Span, key_of, whole};
use crate::hit::Target;
use crate::views::session::agent_pane::parts::changes;
use crate::views::session::aside::rows::{INDENT, said};
use crate::views::session::diff::is_read;
use crate::views::session::files::rows::status_role;

/// The list's one block.
const FILES: u64 = 0x4649_4c45;

/// The stamps of what the list reads.
pub(crate) fn stamp(app: &AppState, ui: &Ui) -> u64 {
    let held = (ui.session.flat, ui.session.closed.stamp());
    key_of((app.workspace.stamp(), app.session.selected_stamp(), held))
}

/// The file the Diff shows.
pub(crate) fn chosen(app: &AppState, ui: &Ui) -> Vec<Target> {
    let focused = app.workspace.diff(ui.session.slot()).changes.focused();
    focused
        .map(|one| Target::File(one.to_string()))
        .into_iter()
        .collect()
}

/// The files, each an item under its path, every row folding back to its directory.
pub(crate) fn blocks<'a>(app: &'a AppState, ui: &Ui, cols: usize) -> Vec<(u64, Itemed<'a>)> {
    let slot = ui.session.slot();
    let files: Vec<&FileDiff> = super::super::changed(app, slot).iter().collect();
    if files.is_empty() {
        return vec![(FILES, whole(vec![said("nothing changed", Role::Faint)]))];
    }
    let mut out = Out::new(&());
    let mut dirs: Vec<(usize, String)> = Vec::new();
    for one in tree::lines(&files, ui.session.flat, &ui.session.closed) {
        dirs.retain(|(depth, _)| *depth < one.depth);
        let back = dirs.last().map(|(_, path)| Folding {
            target: Target::Group(path.clone()),
            head: false,
            open: true,
        });
        out.item(&one.path);
        let mut row = match one.kind {
            Kind::Dir(open, count) => {
                dirs.push((one.depth, one.path.clone()));
                dir(&one, (open, count), cols)
            }
            Kind::File(file, ref folder) => file_row(app, &one, (file, folder.as_deref())),
        };
        if row.fold.is_none() {
            row.fold = back;
        }
        out.push(row);
    }
    vec![(FILES, out.itemed())]
}

/// `▾ src`, how many files it holds while folded.
fn dir<'a>(one: &Line, (open, count): (bool, usize), cols: usize) -> Row<'a> {
    let said = vec![Span::named(one.name.clone(), Role::Muted)];
    let target = Target::Group(one.path.clone());
    let fold = Fold::new(
        Look::Node(one.depth * INDENT, Role::Faint),
        said,
        (target, open),
    );
    let files = match count {
        1 => "1 file".to_string(),
        many => format!("{many} files"),
    };
    let end = (!open).then(|| vec![Span::thin(files, Role::Faint)]);
    fold.ended(end.unwrap_or_default()).head(cols)
}

/// A file's name and its folder in the flat list; its counts and its git letter at the end.
fn file_row<'a>(app: &AppState, one: &Line, (file, folder): (&FileDiff, Option<&str>)) -> Row<'a> {
    let read = is_read(app, &file.path);
    let dim = |role: Role| if read { Role::Ghost } else { role };
    let mut row = Row::blank();
    row.to(one.depth * INDENT + 2);
    row.push(Span::named(one.name.clone(), dim(Role::Text)));
    if let Some(folder) = folder {
        row.push(Span::gap(1));
        row.push(Span::thin(folder.to_string(), Role::Ghost));
    }
    let counts = changes((file.added, file.deleted)).into_iter();
    row.end = counts
        .map(|one| Span {
            ink: Ink::Role(dim(one.ink.role())),
            ..one
        })
        .collect();
    let role = dim(status_role(file.status));
    row.end.push(Span::gap(1));
    row.end
        .push(Span::sign(file.status.letter().to_string(), role));
    row.target = Some(Target::File(file.path.clone()));
    row
}

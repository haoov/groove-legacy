//! The Files mode's sidebar: the files open, then the worktree as a tree, on the grid.

use groove_controllers::AppState;
use groove_controllers::workspace_service::Opened;
use groove_gfx::Rect;
use groove_types::FileDiff;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Heading;

use super::super::explorer;
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::{Face, Folding, Itemed, Out, Row, Span, key_of};
use crate::hit::Target;
use crate::views::session::aside::rows::{cap, closing, said};

/// The blocks: the files open, the worktree.
const OPEN: u64 = 0x4f50_454e;
const TREE: u64 = 0x5452_4545;

/// `FILES · groove`: the worktree's repo as its note.
pub fn head(ctx: &mut Ctx, app: &AppState, row: Rect) {
    let worktree = app.session.selected_worktree();
    let repo = worktree.map(|one| crate::views::name_of(one.repo.as_str()).to_string());
    let heading = Heading::new("files").fold(true);
    match &repo {
        Some(repo) => heading.note(repo).draw(ctx, row),
        None => heading.draw(ctx, row),
    }
}

/// The stamps of what the rows read.
pub(crate) fn stamp(app: &AppState, ui: &Ui) -> u64 {
    let read = (app.workspace.stamp(), app.session.selected_stamp());
    let held = (ui.session.opened.stamp(), ui.session.naming.stamp());
    key_of((read, app.delivery.held_stamp(), held))
}

/// The file shown, in the files open and in the tree.
pub(crate) fn chosen(app: &AppState) -> Vec<Target> {
    let Some(active) = app.workspace.active() else {
        return Vec::new();
    };
    let path = active.path.clone();
    vec![Target::OpenTab(path.clone()), Target::File(path)]
}

/// The files open, each an item under its path, then the tree.
pub(crate) fn blocks<'a>(app: &'a AppState, ui: &Ui, cols: usize) -> Vec<(u64, Itemed<'a>)> {
    let open = app.workspace.buffers().map(|one| one.all());
    let open = open.unwrap_or_default();
    let mut out = Vec::new();
    if !open.is_empty() {
        let mut items = vec![(key_of("open"), vec![cap("open", open.len())])];
        items.extend(
            open.iter()
                .map(|one| (key_of(&one.path), vec![opened(app, one)])),
        );
        out.push((OPEN, items));
    }
    out.push((TREE, tree(app, ui, (cols, !open.is_empty()))));
    out
}

/// The worktree's rows under `WORKTREE` when files are open, each folding back to its directory.
fn tree<'a>(app: &AppState, ui: &Ui, (cols, headed): (usize, bool)) -> Itemed<'a> {
    let worktree = groove_controllers::workspace::Slot::Worktree;
    let changed: Vec<&FileDiff> = super::super::changed(app, worktree).iter().collect();
    let paths = (app.workspace.paths(), app.workspace.paths_stamp());
    let rows = explorer::rows(paths, &changed, ui);
    let mut out = Out::new(&());
    if headed {
        out.item("worktree");
        out.push(cap("worktree", 0));
    }
    if rows.is_empty() {
        out.item("said");
        out.push(said(super::super::empty(app), Role::Faint));
    }
    let mut dirs: Vec<(usize, String)> = Vec::new();
    for one in &rows {
        dirs.retain(|(depth, _)| *depth < one.depth);
        let back = dirs.last().map(|(_, path)| Folding {
            target: Target::Dir(path.clone()),
            head: false,
        });
        out.item(("path", &one.path));
        let mut row = explorer::row(app, ui, one, cols);
        if one.dir && !one.path.is_empty() {
            dirs.push((one.depth, one.path.clone()));
        }
        if row.fold.is_none() {
            row.fold = back;
        }
        out.push(row);
    }
    out.itemed()
}

/// An open file: italic as the preview, its dot while unsaved, its cross under the pointer.
fn opened<'a>(app: &AppState, file: &Opened) -> Row<'a> {
    let path = file.path.as_str();
    let preview = app
        .workspace
        .buffers()
        .is_some_and(|all| all.previews(path));
    let name = Span::named(crate::views::name_of(path).to_string(), Role::Text);
    let mut row = Row::of(vec![if preview { name.face(Face::Em) } else { name }]);
    if file.new.dirty() {
        row.end = vec![Span::icon(Mark::Modified, Role::Faint)];
    }
    closing(&mut row, Target::CloseTab(file.path.clone()));
    row.target = Some(Target::OpenTab(file.path.clone()));
    row
}

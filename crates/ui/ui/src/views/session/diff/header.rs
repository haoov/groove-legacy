//! The row above the rows, on the grid: the file, what it counts, then the views and the read box.

use groove_controllers::AppState;
use groove_controllers::workspace_service::Up;
use groove_gfx::Rect;
use groove_types::{CommitEntry, Config, DiffMode, DiffView, LanguageServer};
use groove_ui_kit::base::style::Role;

use crate::Ui;
use crate::components::cells::cell;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::rule::{Piece, pieces, tab};

/// `alpha.rs  src/a +2 -1 ✗1 ⚠2`, then `[INLINE] SPLIT  [LOCAL] BASE  [x]` at the right.
pub(super) fn changed(ctx: &mut Ctx, line: Rect, app: &AppState, ui: &Ui) {
    let path = app.workspace.changes.focused().map(str::to_string);
    let mut end = switches(app, ui);
    let Some(path) = path else {
        return ends(ctx, line, (Vec::new(), end));
    };
    let read = super::row::is_read(app, &path);
    let (mark, role) = if read {
        ("[x]", Role::Accent)
    } else {
        ("[ ]", Role::Faint)
    };
    end.push(("  ".into(), Role::Faint, None));
    end.push((mark.into(), role, Some(Target::Read(path.clone()))));
    let (folder, name) = path.rsplit_once('/').unwrap_or(("", &path));
    let name_role = if read { Role::Faint } else { Role::Text };
    let mut start = vec![(name.to_string(), name_role, None)];
    if !folder.is_empty() {
        start.push((format!("  {folder}"), Role::Faint, None));
    }
    start.extend(counts(app, &path));
    ends(ctx, line, (start, end));
}

/// `src/a/alpha.rs ● +2 -1 ✗1 ⚠2  ● rust-analyzer`: the open file, its path cut from the left.
pub(super) fn written(ctx: &mut Ctx, line: Rect, app: &AppState, path: &str) {
    let dirty = app
        .workspace
        .buffer(path)
        .is_some_and(|open| open.new.dirty());
    let mut after: Vec<Piece> = Vec::new();
    if dirty {
        after.push((" ●".into(), Role::Warn, None));
    }
    after.extend(counts(app, path));
    for (name, up) in servers_of(app, path) {
        let role = match up {
            Up::Ready => Role::Ok,
            Up::Starting => Role::Working,
            Up::Down => Role::Bad,
        };
        after.push(("  ●".into(), role, None));
        after.push((format!(" {name}"), Role::Faint, None));
    }
    let cols = (line.w / cell(ctx)).floor() as usize;
    let wide: usize = after.iter().map(|(text, ..)| text.chars().count()).sum();
    let mut start = vec![(
        cut_start(path, cols.saturating_sub(wide)),
        Role::Muted,
        None,
    )];
    start.extend(after);
    pieces(ctx, line, 0, start);
}

/// `commit 3f2a91c  fix(ui): light tints · Alex`, then `← working tree` at the right.
pub(super) fn committed(ctx: &mut Ctx, line: Rect, one: &CommitEntry) {
    let subject = one.message.lines().next().unwrap_or_default();
    let start = vec![
        ("commit ".into(), Role::Accent, None),
        (one.short_sha.clone(), Role::Text, None),
        (format!("  {subject} · {}", one.author), Role::Muted, None),
    ];
    let end = vec![("← working tree".into(), Role::Accent, Some(Target::Working))];
    ends(ctx, line, (start, end));
}

/// `start` from the left, `end` against the right; `start` cut where they would meet.
fn ends(ctx: &mut Ctx, line: Rect, (start, end): (Vec<Piece>, Vec<Piece>)) {
    let cols = (line.w / cell(ctx)).floor() as usize;
    let wide: usize = end.iter().map(|(text, ..)| text.chars().count()).sum();
    let from = cols.saturating_sub(wide);
    let mut room = from.saturating_sub(1);
    let mut kept = Vec::new();
    for (text, role, target) in start {
        let shown = cut_end(&text, room);
        room = room.saturating_sub(shown.chars().count());
        kept.push((shown, role, target));
    }
    pieces(ctx, line, 0, kept);
    pieces(ctx, line, from, end);
}

/// The views, then what the change is read against unless it is read-only.
fn switches(app: &AppState, ui: &Ui) -> Vec<Piece> {
    let mut end = Vec::new();
    let view = ui.session.layout;
    for one in DiffView::ALL {
        let label = one.label().to_uppercase();
        tab(&mut end, &label, (one == view, Target::Layout(one)));
    }
    if !app.workspace.readonly() {
        end.push((" ".into(), Role::Faint, None));
        let mode = app.workspace.mode;
        for one in DiffMode::ALL {
            let label = one.label().to_uppercase();
            tab(&mut end, &label, (one == mode, Target::Against(one)));
        }
    }
    end
}

/// ` +2 -1 ✗1 ⚠2`, each only where it counts something.
fn counts(app: &AppState, path: &str) -> Vec<Piece> {
    let (added, deleted) = super::row::counted(app, path).unwrap_or_default();
    let (errors, warnings) = super::faults::tally(app, path).unwrap_or_default();
    let shown = [
        (" +", added, Role::Ok),
        (" -", deleted, Role::Bad),
        (" ✗", errors, Role::Bad),
        (" ⚠", warnings, Role::Warn),
    ];
    let counted = shown.into_iter().filter(|(_, count, _)| *count > 0);
    counted
        .map(|(sign, count, role)| (format!("{sign}{count}"), role, None))
        .collect()
}

/// `text` cut to `cols` characters from its end, `…` where it was cut.
fn cut_end(text: &str, cols: usize) -> String {
    let count = text.chars().count();
    if count <= cols {
        return text.to_string();
    }
    let kept: String = text.chars().take(cols.saturating_sub(1)).collect();
    if cols == 0 { kept } else { kept + "…" }
}

/// `text` cut to `cols` characters from its start, `…` where it was cut.
fn cut_start(text: &str, cols: usize) -> String {
    let count = text.chars().count();
    if count <= cols {
        return text.to_string();
    }
    let kept: String = text.chars().skip(count + 1 - cols.max(1)).collect();
    if cols == 0 {
        kept
    } else {
        format!("…{kept}")
    }
}

/// The servers of the open file's language that have started, and where each stands.
fn servers_of(app: &AppState, path: &str) -> Vec<(String, Up)> {
    let (Some(worktree), Some(open)) =
        (app.workspace.worktree.as_ref(), app.workspace.buffer(path))
    else {
        return Vec::new();
    };
    let Some(language) = open.new.document().language() else {
        return Vec::new();
    };
    let config = app.config.config.as_ref();
    let named = config.map_or_else(LanguageServer::defaults, Config::servers);
    let states = app.workspace.servers.states(worktree);
    named
        .into_iter()
        .filter(|one| one.serves(language.id()))
        .filter_map(|one| states.iter().find(|(name, _)| *name == one.name).cloned())
        .collect()
}

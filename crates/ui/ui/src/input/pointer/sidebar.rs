//! What a click on the sidebar's own rows does: its scope, its twisties, its bars.

use groove_controllers::Command;
use groove_controllers::workspace::Slot;

use crate::Ui;

/// `DIFF` on the anchor's file at its line.
pub(super) fn revealed(ui: &mut Ui, anchor: groove_types::Anchor) -> Vec<Command> {
    ui.focus = crate::Focus::Middle;
    ui.session.pick(crate::views::session::View::Diff);
    ui.session.revealing = Some((anchor.path.clone(), anchor.start_line));
    shown(ui, Slot::Worktree, anchor.path)
}

/// The change of `slot` on one file, from its top.
pub(super) fn shown(ui: &mut Ui, slot: Slot, path: String) -> Vec<Command> {
    (*ui.session.scroll_mut(), *ui.session.across_mut()) = (0.0, 0.0);
    let focus = groove_controllers::workspace::Command::Focus {
        slot,
        path: Some(path),
    };
    vec![Command::Workspace(focus)]
}

/// A directory's twisty: the explorer's opens or shuts, the changed list's folds or opens.
pub(super) fn twisty(ui: &mut Ui, target: crate::hit::Target) -> Vec<Command> {
    let (held, path) = match target {
        crate::hit::Target::Dir(path) => (&mut ui.session.opened, path),
        crate::hit::Target::Group(dir) => (&mut ui.session.closed, dir),
        _ => return Vec::new(),
    };
    groove_types::toggle(held, path);
    Vec::new()
}

/// The keyboard back into the find bar, at the end of what it holds.
pub(super) fn finding(ui: &mut Ui) -> Vec<Command> {
    if let Some(find) = ui.session.find.as_mut() {
        find.typing = true;
        find.query.entered();
    }
    Vec::new()
}

/// What a click on `target` does, from the keyboard: at the middle of where it was drawn.
pub(in crate::input) fn act_on(
    target: crate::hit::Target,
    ui: &mut crate::Ui,
    app: &groove_controllers::AppState,
    (hits, metrics): (&crate::hit::Hits, groove_ui_kit::base::ctx::Metrics),
) -> Vec<groove_controllers::Command> {
    let point = hits.rect_of(&target).map_or((0.0, 0.0), |rect| {
        (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0)
    });
    super::acted(Some(target), point, ui, app, hits, metrics)
}

//! Which pane a click lands in.

use crate::hit::Target;
use crate::{Focus, Ui};

/// The pane a click lands in, the search bars let go of the keys when it is none of theirs.
pub(super) fn focused(target: &Option<Target>, ui: &mut Ui) {
    ui.focus = pane(target, ui.focus);
    if matches!(ui.focus, Focus::Drawer | Focus::Rail) {
        if let Some(find) = ui.session.find.as_mut() {
            find.typing = false;
        }
        ui.session.resources.typing = false;
    }
}

/// A row of the sidebar's lists, or what changes the list: the keys leave the commit box.
fn listed(target: &Option<Target>) -> bool {
    matches!(
        target,
        Some(Target::File(_) | Target::Dir(_) | Target::Group(_) | Target::Commit(_))
    )
}

/// The pane a click lands in. What it lands on says which.
fn pane(target: &Option<Target>, focus: Focus) -> Focus {
    match target {
        Some(Target::Session(_) | Target::FeedLine(..)) => Focus::Rail,
        Some(Target::Agent | Target::Chat) => Focus::Middle,
        Some(Target::Prompt) => Focus::Drawer,
        Some(Target::File(_) | Target::Commit(_)) => Focus::Middle,
        Some(Target::Shell(_)) => Focus::Drawer,
        Some(Target::Code) | Some(Target::Layout(_)) | Some(Target::Against(_)) => Focus::Middle,
        Some(
            Target::Overview
            | Target::Resume(_)
            | Target::Worktree(_)
            | Target::Link(_)
            | Target::ResourceRow(_)
            | Target::ResourceShow(..)
            | Target::ResourceSearch
            | Target::ArgoSearch
            | Target::ResourceKind(_)
            | Target::ResourceGroup(_)
            | Target::ResourceSort(_)
            | Target::ResourceTab(_)
            | Target::ResourceClose(_)
            | Target::ResourceView(_)
            | Target::ArgoSync
            | Target::ArgoRefresh
            | Target::YamlWrite(_)
            | Target::YamlApply
            | Target::ArgoFilter(_)
            | Target::ResourceFold(..)
            | Target::ContainerUsage(..)
            | Target::ResourceSection(_)
            | Target::ResourceOpen(_)
            | Target::ResourceDrift(..)
            | Target::ResourceCopy(..)
            | Target::ResourceFollow(_)
            | Target::LogSource(_)
            | Target::LogPrevious(_)
            | Target::LogRange
            | Target::LogFollow
            | Target::ResourcePin
            | Target::PinnedList(_)
            | Target::Unpin(_),
        ) => Focus::Middle,
        Some(target) if listed(&Some(target.clone())) => Focus::Sidebar,
        _ => focus,
    }
}

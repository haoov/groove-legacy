//! What the surface shows, and how far it is scrolled each way.

use groove_controllers::workspace::Slot;
use groove_types::DiffView;

use super::resources::ObjectView;
use super::{SessionUi, View};

/// What the code surface draws: the active file, or the change in one of its views.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    File,
    Stream(DiffView),
}

/// One code surface, by what it shows; each keeps its own scroll and its own layout in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Surface {
    Diff,
    File,
    /// An object's YAML, logs or drift in the Kubernetes mode.
    Object,
    /// A job's log in the MR mode.
    Job,
    /// The open object on a view pinned to its pane, beside the object on its own.
    Pinned,
    /// The change of the cluster write the ask pane shows.
    Ask,
}

impl Surface {
    pub const ALL: [Surface; 6] = [
        Surface::Diff,
        Surface::File,
        Surface::Object,
        Surface::Job,
        Surface::Pinned,
        Surface::Ask,
    ];

    pub fn at(self) -> usize {
        match self {
            Surface::Diff => 0,
            Surface::File => 1,
            Surface::Object => 2,
            Surface::Job => 3,
            Surface::Pinned => 4,
            Surface::Ask => 5,
        }
    }
}

impl Default for Face {
    fn default() -> Self {
        Face::Stream(DiffView::default())
    }
}

impl SessionUi {
    /// What the surface shows: a buffer whole, in Files or an object's YAML, or the change.
    pub fn face(&self) -> Face {
        match self.code_view() {
            View::Files => Face::File,
            View::Kubernetes(_) if self.edits_object() => Face::File,
            View::Job => Face::File,
            _ => Face::Stream(self.layout),
        }
    }

    /// Whether the surface draws the find bar: over a diff's rows or the editor's.
    pub fn finds(&self) -> bool {
        if self.drawn.get().is_some_and(|one| one != self.view) {
            return false;
        }
        match self.code_view() {
            View::Diff | View::Files => true,
            View::Kubernetes(_) => self.edits_object() || self.shows_drift(),
            View::Job => true,
            View::Forge | View::Overview | View::Agent | View::Graphs | View::Ask => false,
        }
    }

    /// The open object's view in the pane drawn, or the one with the keys: pinned, or its own.
    pub fn object_view(&self) -> Option<ObjectView> {
        let tab = self.resources.tab()?;
        match self.code_view() {
            View::Kubernetes(Some(pinned)) => Some(pinned),
            _ => Some(tab.view),
        }
    }

    fn edits_object(&self) -> bool {
        self.object_view().is_some_and(ObjectView::edits)
    }

    pub(crate) fn shows_drift(&self) -> bool {
        self.object_view() == Some(ObjectView::Diff)
    }

    /// The code surface of the mode drawn, or of the one with the keys.
    pub fn surface(&self) -> Surface {
        match self.code_view() {
            View::Files => Surface::File,
            View::Kubernetes(None) => Surface::Object,
            View::Kubernetes(Some(_)) => Surface::Pinned,
            View::Job => Surface::Job,
            View::Ask => Surface::Ask,
            _ => Surface::Diff,
        }
    }

    /// The change the pane drawn, or the one with the keys, shows: the drift on an object's Diff,
    /// the cluster write waiting in the ask pane, else the worktree's.
    pub fn slot(&self) -> Slot {
        self.slot_of(self.code_view())
    }

    /// The change `view` shows.
    pub fn slot_of(&self, view: View) -> Slot {
        let tab = self.resources.tab().map(|one| one.view);
        match view {
            View::Kubernetes(pinned) if tab.and(pinned.or(tab)) == Some(ObjectView::Diff) => {
                Slot::Drift
            }
            View::Ask => Slot::Write,
            _ => Slot::Worktree,
        }
    }

    /// The object view a Kubernetes pane is pinned to, if one is.
    pub fn pinned(&self) -> Option<ObjectView> {
        self.shown().into_iter().find_map(|one| match one {
            View::Kubernetes(pinned) => pinned,
            _ => None,
        })
    }

    /// Whether a pane pinned to the open pod's logs follows their end.
    fn pinned_follows(&self) -> bool {
        let logs = self.shows(View::Kubernetes(Some(ObjectView::Logs)));
        logs && self.resources.tab().is_some_and(|one| one.logs.following)
    }

    /// How far the surface the mode shows is scrolled.
    pub fn scroll(&self) -> f32 {
        self.scroll_of(self.surface())
    }

    pub fn scroll_mut(&mut self) -> &mut f32 {
        self.scroll_of_mut(self.surface())
    }

    /// How far the surface the mode shows is scrolled sideways.
    pub fn across(&self) -> f32 {
        self.across_of(self.surface())
    }

    pub fn across_mut(&mut self) -> &mut f32 {
        self.across_of_mut(self.surface())
    }

    pub fn scroll_of(&self, surface: Surface) -> f32 {
        match surface {
            Surface::Diff => self.diff,
            Surface::File => self.file,
            Surface::Object => self.resources.scroll(),
            Surface::Job => self.job_scroll,
            Surface::Ask => self.ask_scroll,
            Surface::Pinned if self.pinned_follows() => f32::MAX,
            Surface::Pinned => self.pod_scroll,
        }
    }

    pub fn scroll_of_mut(&mut self, surface: Surface) -> &mut f32 {
        match surface {
            Surface::Diff => &mut self.diff,
            Surface::File => &mut self.file,
            Surface::Object => self.resources.scroll_mut(),
            Surface::Job => &mut self.job_scroll,
            Surface::Ask => &mut self.ask_scroll,
            Surface::Pinned => {
                if let Some(tab) = self.resources.tab_mut() {
                    tab.logs.following = false;
                }
                &mut self.pod_scroll
            }
        }
    }

    pub fn across_of(&self, surface: Surface) -> f32 {
        match surface {
            Surface::Diff => self.diff_across,
            Surface::File => self.file_across,
            Surface::Object => self.resources.across(),
            Surface::Job => self.job_across,
            Surface::Ask => self.ask_across,
            Surface::Pinned => self.pod_across,
        }
    }

    pub fn across_of_mut(&mut self, surface: Surface) -> &mut f32 {
        match surface {
            Surface::Diff => &mut self.diff_across,
            Surface::File => &mut self.file_across,
            Surface::Object => self.resources.across_mut(),
            Surface::Job => &mut self.job_across,
            Surface::Ask => &mut self.ask_across,
            Surface::Pinned => &mut self.pod_across,
        }
    }
}

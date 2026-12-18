//! What the session surface remembers between frames.

use groove_types::DiffView;

pub use super::face::{Face, Surface};
pub use super::mode::{Mode, View};
pub use kept::Kept;
pub use noting::{Drafted, Noting};
pub use prompt::Prompt;

mod kept;
mod noting;
mod prompt;

use super::find::Finding;
use groove_ui_kit::widgets::Field;

/// What the session surface remembers between frames.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SessionUi {
    /// What the pane with the keys shows.
    pub view: View,
    /// The view last shown in each mode, by `Mode::at`, which its tab brings back.
    pub last: [Option<View>; 5],
    /// The middle's panes, the one with the keys showing `view`.
    pub panes: crate::panes::Pane,
    /// The panes of each other session that was split when left, with the view that had the keys.
    pub panes_of: std::collections::BTreeMap<groove_types::SessionId, (View, crate::panes::Pane)>,
    /// The mode shown when last settled.
    pub settled: View,
    /// The mode to bring up once the repo asked for is selected and read, and its commit shown when one.
    pub going: Option<(View, Option<String>)>,
    /// The file and line an edit's link opened, scrolled to once the diff holds them.
    pub revealing: Option<(String, u32)>,
    /// The session and the worktree selected when last settled.
    pub seen: (
        Option<groove_types::SessionId>,
        Option<groove_types::WorktreeId>,
    ),
    /// The session just entered, which opens a terminal if it holds none.
    pub owed_shell: Option<groove_types::SessionId>,
    /// How far the sidebar's list is scrolled, in pixels.
    pub files: f32,
    /// How far the sidebar itself is scrolled, in pixels.
    pub aside: f32,
    pub kept: Kept,
    /// The user folded the sidebar away.
    pub folded: bool,
    /// The rows the terminal uses, the drawer fitted to them; `None` while it is not.
    pub used: Option<crate::layout::Used>,
    /// The selected session holds a terminal.
    pub shell: bool,
    pub grids: super::manual::GridsUi,
    /// A commit is shown in place of the working tree.
    pub reading: bool,
    /// The selected session waits on a cluster write, its change on the Diff under the ask.
    pub reviewing: bool,
    /// The mode the session stood on before a cluster write took it to the Diff.
    pub left: Option<(groove_types::SessionId, View)>,
    /// How far the stream is scrolled, in pixels.
    pub diff: f32,
    /// How far the active file is scrolled, in pixels.
    pub file: f32,
    /// How far the stream's text and the file's are scrolled sideways, in pixels.
    pub diff_across: f32,
    pub file_across: f32,
    /// How far a job's log is scrolled, down and sideways, in pixels.
    pub job_scroll: f32,
    pub job_across: f32,
    /// Where a job's log stands, and its rows kept across frames.
    pub job_place: crate::views::grid::Place,
    pub job_counted: crate::views::grid::Counted,
    /// How far a pod's logs beside Kubernetes are scrolled, down and sideways, in pixels.
    pub pod_scroll: f32,
    pub pod_across: f32,
    /// The mode of the pane being drawn, while one is.
    pub drawn: std::cell::Cell<Option<View>>,
    /// The caret the file view last scrolled to.
    pub followed: Option<groove_types::Caret>,
    /// The landing of a definition the view last centred on.
    pub centred: u64,
    /// The completion ask the list's chosen row belongs to, and that row.
    pub chosen: (u64, usize),
    /// The line the caret rests on, and the frame tick it came to rest at.
    pub rest: Option<(crate::views::session::diff::Spot, u64)>,
    /// The spot of an open file the pointer stands on, and the one it last came to rest on.
    pub pointed: Option<crate::views::session::diff::Pointed>,
    pub pointer_rest: Option<(crate::views::session::diff::Pointed, u64)>,
    /// Where the caret stood at which revision and since when, and the word once it rested.
    pub word_rest: Option<((crate::views::session::diff::Pointed, u64), u64)>,
    pub word: Option<String>,
    /// The blocks folded in each file, by the line that opens them.
    pub folds: std::collections::BTreeMap<String, crate::views::session::diff::blocks::Folds>,
    /// The pipeline's stages the user folded or opened against their default.
    pub stages: std::collections::BTreeSet<String>,
    /// What the MR's activity shows.
    pub activity: crate::views::session::mr::Shown,
    pub forge: crate::views::session::mr::ForgeUi,
    pub overview_ui: crate::views::session::overview::OverviewUi,
    /// The Overview's and the MR's cards the user folded, by key.
    pub cards: groove_types::Stamped<std::collections::BTreeSet<String>>,
    /// A step's words being typed on the PLAN card.
    pub planning: groove_types::Stamped<Option<super::plan::Planning>>,
    /// Where a carried step would land, counted over the steps.
    pub step_drop: Option<usize>,
    /// Which of the two views the stream is drawn in.
    pub layout: DiffView,
    /// The bar over the rows, while a search of them is live.
    pub find: Option<Finding>,
    /// The explorer's own directories that stand open.
    pub opened: std::collections::BTreeSet<String>,
    /// The changed list's directories folded over their files.
    pub closed: std::collections::BTreeSet<String>,
    /// The modes Diff lists the changed files flat rather than as a tree.
    pub flat: bool,
    /// A path being named, where the tree asked for it.
    pub naming: Option<Naming>,
    /// A reply being typed under a thread.
    pub noting: groove_types::Stamped<Option<Noting>>,
    /// The resolved threads opened out of their fold.
    pub unfolded: Vec<String>,
    /// The row NORMAL holds where no line stands, and the caret it was held at.
    pub held_row: Option<(Surface, usize, groove_types::Caret)>,
    /// The display column `j` `k` keep, and the caret they left, until it moves another way.
    pub wanted: Option<(Surface, usize, groove_types::Caret)>,
    pub resources: crate::views::session::resources::ResourcesUi,
    /// The Graphs mode's cursor and form.
    pub graphs: crate::views::session::graphs::GraphsUi,
    /// How far the Graphs mode is scrolled, in pixels.
    pub graphs_scroll: f32,
    /// The Kubernetes mode of each other session, as it was left.
    pub resources_of: std::collections::BTreeMap<
        groove_types::SessionId,
        crate::views::session::resources::ResourcesUi,
    >,
}

/// A name being typed in the tree: what it is for, and where it stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Naming {
    pub asked: NameFor,
    /// The directory a new path goes in, or the path being renamed or copied.
    pub at: String,
    pub field: Field,
}

impl Naming {
    /// A name asked for at this path, prefilled with what it starts from.
    pub fn new(asked: NameFor, at: &str, from: &str) -> Self {
        let mut field = Field::default();
        field.set(from);
        Self {
            asked,
            at: at.to_string(),
            field,
        }
    }

    /// What the name says, with nothing around it.
    pub fn named(&self) -> &str {
        self.field.text().trim()
    }
}

/// What a name typed in the tree is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameFor {
    File,
    Folder,
    Rename,
    Copy,
}

impl SessionUi {
    /// Whether a bar has the keyboard.
    pub fn typing(&self) -> bool {
        self.find.as_ref().is_some_and(|find| find.typing) || self.noting.is_some()
    }

    /// A file or an object opened elsewhere brings its mode up; the Diff keeps the middle.
    pub fn bring(&mut self, view: View) {
        if self.view != View::Diff {
            self.pick(view);
        }
    }
}

impl SessionUi {
    /// The mode brought up once what it waits for stands; nothing moves when it failed.
    pub fn arrive(&mut self, app: &groove_controllers::AppState) {
        let Some((mode, sha)) = self.going.clone() else {
            return;
        };
        if app.workspace.revision.is_some() {
            return;
        }
        let shown = app.workspace.commit.as_ref().map(|one| &one.sha);
        if sha.is_none() || shown == sha.as_ref() {
            self.bring(mode);
        }
        self.going = None;
    }
}

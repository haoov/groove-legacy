//! What a mark means. The shape it becomes is the renderer's.

use groove_gfx::Icon;

/// An icon by meaning. A view never names a shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Task,
    Explorer,
    Review,
    Board,
    Settings,
    /// Something is in flight; drawn turning.
    Busy,
    /// Commits this branch has and origin does not.
    Ahead,
    Behind,
    Staged,
    Modified,
    /// A file the reader has marked read.
    Read,
    /// What a search bar carries.
    Search,
    /// What opens a picker.
    Down,
    /// What folds the sidebar away.
    Sidebar,
    /// A note somebody left on the MR.
    Note,
    /// What takes a thing away.
    Close,
    /// What opens a thing where it lives, outside Groove.
    Outward,
    /// A task list's item, open and done.
    Unticked,
    Ticked,
    /// A directory of a file list, shut and open.
    Folder,
    FolderOpen,
    /// The hue a cluster context wears.
    Context,
    /// Before the cluster pickers.
    Cluster,
    /// What copies a value, and what it turns to once copied.
    Copy,
    Copied,
    Overview,
    Add,
    Reload,
    Terminal,
    Agent,
    Theme,
    Split,
    Inline,
    File,
    /// What writes a thing again.
    Edit,
    /// What a language server found wrong in a file, and what it warns of.
    Errors,
    Warnings,
    /// An item of a list: a happening on an MR, a review's finding.
    Item,
    /// An agent the agent sent.
    Sent,
    /// How a thing stands, in its colour.
    State,
    /// A condition met, or not.
    Met,
    Unmet,
}

impl Mark {
    /// The turn that points a mark the other way.
    pub const UPWARDS: u8 = Icon::TURNS / 2;
    /// The turn that points it to the right.
    pub const RIGHTWARDS: u8 = Icon::TURNS * 3 / 4;

    pub fn shape(self) -> Icon {
        match self {
            Mark::Task => Icon::Flag,
            Mark::Explorer => Icon::Compass,
            Mark::Review => Icon::PullRequest,
            Mark::Board => Icon::Kanban,
            Mark::Settings => Icon::Gear,
            Mark::Busy => Icon::Notch,
            Mark::Ahead => Icon::ArrowUp,
            Mark::Behind => Icon::ArrowDown,
            Mark::Staged => Icon::Plus,
            Mark::Modified | Mark::Context | Mark::Warnings | Mark::State => Icon::Dot,
            Mark::Cluster => Icon::Kubernetes,
            Mark::Read | Mark::Copied | Mark::Met => Icon::Check,
            Mark::Copy => Icon::Copy,
            Mark::Search => Icon::Glass,
            Mark::Down => Icon::CaretDown,
            Mark::Sidebar => Icon::Sidebar,
            Mark::Note => Icon::Chat,
            Mark::Close | Mark::Errors | Mark::Unmet => Icon::Cross,
            Mark::Edit => Icon::Pencil,
            Mark::Outward => Icon::Outward,
            Mark::Unticked => Icon::Box,
            Mark::Ticked => Icon::Ticked,
            Mark::Folder => Icon::Folder,
            Mark::FolderOpen => Icon::FolderOpen,
            Mark::Overview => Icon::Eye,
            Mark::Add => Icon::Plus,
            Mark::Reload => Icon::Notch,
            Mark::Terminal => Icon::Terminal,
            Mark::Agent => Icon::Robot,
            Mark::Theme => Icon::Palette,
            Mark::Split => Icon::Columns,
            Mark::Inline => Icon::Rows,
            Mark::File => Icon::File,
            Mark::Item => Icon::Square,
            Mark::Sent => Icon::Diamond,
        }
    }
}

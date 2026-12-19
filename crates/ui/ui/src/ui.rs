//! The ui's own state: what stands over the surface, what the pointer holds, and the views' parts.

use groove_controllers::{AppState, Command};

use crate::{BoardUi, Drag, Focus, Menu, RailUi, SessionUi, Split, Target, palette, views};

pub use views::session::agent_pane::AgentUi;

/// What is the ui's alone: each view's part, focus, the overlay, the pointer, the caches. Never in `AppState`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Ui {
    pub focus: Focus,
    /// The region whose key mode was switched from its first, and to what.
    pub switched: Option<((Focus, crate::keymode::Region), crate::keymode::KeyMode)>,
    /// What stands over the surface and takes the next key or click.
    pub overlay: Option<Overlay>,
    /// Where the rows of the menu or the popup open stand.
    pub popup: views::overlays::PopupGrid,
    pub session: SessionUi,
    pub rail: RailUi,
    pub board: BoardUi,
    pub settings: views::settings::SettingsUi,
    pub agent: AgentUi,
    pub split: Split,
    /// What the pointer's button holds while it is down.
    pub held: Option<Held>,
    /// The last press, for the next one to know whether it carries on the same click.
    pub clicked: Option<Click>,
    /// What the pointer is over, for the row under it to say so, and where it stands.
    pub hover: Option<Target>,
    pub at: (f32, f32),
    /// What the user moved and is still moving.
    pub motion: crate::Motion,
    /// What the finder's sources had picked lately.
    pub recent: crate::finder::Recent,
    /// What `/` searches on the pane that has the keys.
    pub slash: Option<crate::grid::Slash>,
}

/// What stands over the surface, one at a time.
#[derive(Debug, Clone, PartialEq)]
pub enum Overlay {
    /// What the right button opened, and where.
    Menu(Menu),
    /// A change about to be thrown away, or a cluster written to, asking first.
    Asking(Asking),
    /// The keys of the region that has them, narrowed to what is typed.
    Keys(Box<crate::components::Input>),
}

/// What the pointer's button holds while it is down.
#[derive(Debug, Clone, PartialEq)]
pub enum Held {
    /// A boundary between columns.
    Edge(Drag),
    /// Text of the open file, being selected.
    Text,
    /// The change map's lens.
    Lens,
    /// A list's scrollbar thumb.
    Thumb(crate::hit::Scroller),
    /// A task of Up next, pressed at `from`, carried to another line.
    Task {
        id: groove_types::ExternalId,
        from: f32,
    },
    /// A step of the plan, pressed at `from`, carried before another.
    Step { id: u32, from: f32 },
    /// A session of the rail, pressed at `from`, `grip` below its row's top, the pointer now at `at`.
    Session {
        id: groove_types::SessionId,
        from: f32,
        grip: f32,
        at: f32,
    },
    /// A selection of our own on a terminal's grid.
    Selecting(Grid),
    /// A terminal's grid, its program sent the reports.
    Clicking(Grid),
    /// A table's column being made wider or narrower.
    Column(crate::columns::Dragged),
    /// Text of the agent's conversation, being selected.
    Reading,
    /// A cut's hairline in the middle, by its number; true while its panes stand beside.
    PaneRule(usize, bool),
    /// Text of Groove's own prompt, being selected.
    Prompt,
}

/// The terminal's grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grid {
    Shell(u64),
}

/// What is asked before a change is thrown away, or a cluster written to.
#[derive(Debug, Clone, PartialEq)]
pub enum Asking {
    /// One open file's tab, with the edits it owes the disk.
    Tab(String),
    /// One path of the explorer, with everything under it.
    Path(String),
    /// A write on the object of a list row.
    Row(Box<views::session::resources::Written>),
    /// A task source turned off, its token and names with it.
    TurnOff(groove_types::ProviderId),
    /// The shared repo let go, its copy with it.
    Unshare,
    /// One skill of the user's own deleted, by its id.
    DeleteSkill(String),
}

/// A press, and how many the pointer has made in the same place in a row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Click {
    pub x: f32,
    pub y: f32,
    pub at: u64,
    pub count: u32,
}

impl Ui {
    pub fn dragging(&self) -> bool {
        matches!(self.held, Some(Held::Edge(_)))
    }

    /// The command line's input: the line of `band`, or its terminal.
    pub fn set_input(&mut self, band: Option<views::session::agent_pane::Band>) {
        self.agent.shell = band.is_none();
        self.agent.band = band.unwrap_or_default();
    }

    /// The line the command line shows, if not its terminal.
    pub fn input(&self) -> Option<views::session::agent_pane::Band> {
        (!self.agent.shell).then_some(self.agent.band)
    }

    pub fn prompting(&self) -> bool {
        !self.agent.shell
    }

    /// Whether the line stands in sight: over the board or Settings, only the `:` line does.
    pub fn line_shown(&self) -> bool {
        let covered = self.board.open || self.settings.open;
        let command = self.agent.band == views::session::agent_pane::Band::Command;
        self.prompting() && (!covered || command)
    }

    /// Whether a line of the command line has the keys.
    pub fn on_line(&self) -> bool {
        self.focus == Focus::Drawer && self.line_shown()
    }

    /// Whether the command line's terminal has the keys.
    pub fn on_terminal(&self) -> bool {
        self.focus == Focus::Drawer && !self.prompting()
    }

    pub fn menu(&self) -> Option<&Menu> {
        match &self.overlay {
            Some(Overlay::Menu(one)) => Some(one),
            _ => None,
        }
    }

    /// The `?` popup open on its top row, nothing typed.
    pub(crate) fn open_keys(&mut self) {
        self.overlay = Some(Overlay::Keys(Default::default()));
        self.popup.place = Default::default();
    }

    /// `ask` asked in the popup.
    pub(crate) fn ask(&mut self, ask: Asking) {
        self.overlay = Some(Overlay::Asking(ask));
        self.popup.asked = groove_types::Revision::next();
    }

    pub fn asking(&self) -> Option<&Asking> {
        match &self.overlay {
            Some(Overlay::Asking(one)) => Some(one),
            _ => None,
        }
    }

    /// What a `:` line ran, applied: Settings up, the window's act done; its commands returned.
    pub(crate) fn ran(&mut self, outcome: palette::Outcome, app: &AppState) -> Vec<Command> {
        let mut commands = outcome.commands;
        if outcome.settings {
            commands.extend(self.open_settings());
        }
        if let Some(act) = outcome.act {
            commands.extend(crate::input::acted(act, self, app));
        }
        commands
    }

    /// Settings over the whole window, the environment and the kubeconfig read again.
    pub(crate) fn open_settings(&mut self) -> Vec<Command> {
        self.settings.open = true;
        self.overlay = None;
        vec![
            Command::Config(groove_controllers::config::Command::CheckEnvironment),
            Command::Cluster(groove_controllers::cluster::Command::ScanContexts),
        ]
    }

    /// Setup opened once, when the first check finds something left and nothing was done yet.
    pub fn settled(&mut self, app: &AppState) {
        let checked = app.config.tools.is_some() && !app.config.checking;
        if self.settings.offered || !checked {
            return;
        }
        self.settings.offered = true;
        if views::settings::rows::setup_left(app) > 0 {
            self.settings.open = true;
            self.settings.form.section = views::settings::Section::Setup;
            self.overlay = None;
        }
    }

    /// Back to the window; a sign-in still running ends with it.
    pub(crate) fn close_settings(&mut self) -> Vec<Command> {
        let settings = &mut self.settings;
        (settings.open, settings.typing, settings.form.binding) = (false, false, None);
        vec![Command::Config(
            groove_controllers::config::Command::EndLogin,
        )]
    }

    /// The overlay taken down when `which` says it is the one standing.
    pub fn close(&mut self, which: impl Fn(&Overlay) -> bool) -> Option<Overlay> {
        match self.overlay.as_ref().is_some_and(which) {
            true => self.overlay.take(),
            false => None,
        }
    }

    /// The task a drag of the plan carries.
    pub fn carried(&self) -> Option<&groove_types::ExternalId> {
        match &self.held {
            Some(Held::Task { id, .. }) => Some(id),
            _ => None,
        }
    }

    /// The pointer is down on something that follows it.
    pub fn pointing(&self) -> bool {
        self.held.is_some()
    }
}

//! Whether the keys command or type: the key mode of the region that has them.

use groove_controllers::AppState;

use crate::editor::Editing;
use crate::input::Key;
use crate::{Focus, Ui};

/// NORMAL keys command, INSERT keys type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyMode {
    Normal,
    Insert,
}

/// The region the keys go to, as the NORMAL keys tell them apart.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Rail,
    Sidebar,
    /// A buffer the middle edits: a file, a job's log, an object's YAML.
    Code,
    /// The Kubernetes list.
    Table,
    /// An object's described view, one row held.
    Object,
    /// The agent's conversation, one row held.
    Chat,
    /// The MR on FORGE, one row held.
    Forge,
    /// The Overview, one row held.
    Overview,
    /// A middle that only scrolls: the charts.
    Reading,
    Terminal,
}

impl Region {
    /// The key mode the region opens in.
    pub fn first(self) -> KeyMode {
        match self {
            Region::Terminal => KeyMode::Insert,
            _ => KeyMode::Normal,
        }
    }

    /// Whether NORMAL keeps a bare key from the region: it would type there.
    pub fn holds_back(self, key: Key) -> bool {
        let edits = matches!(
            key,
            Key::Char(_) | Key::Enter | Key::Tab | Key::Backspace | Key::Delete
        );
        match self {
            Region::Terminal => true,
            Region::Code => edits,
            _ => false,
        }
    }
}

impl Ui {
    /// The region that has the keys.
    pub fn region(&self, app: &AppState) -> Region {
        match self.focus {
            Focus::Rail => Region::Rail,
            Focus::Sidebar => Region::Sidebar,
            Focus::Drawer => Region::Terminal,
            Focus::Middle if Editing::keyed(app, self).is_some() => Region::Code,
            Focus::Middle if self.listing_resources() => Region::Table,
            Focus::Middle if crate::views::session::resources::gridded(app, self) => Region::Object,
            Focus::Middle if self.session.view == crate::View::Agent => Region::Chat,
            Focus::Middle if self.session.view == crate::View::Forge => Region::Forge,
            Focus::Middle if self.session.view == crate::View::Overview => Region::Overview,
            Focus::Middle => Region::Reading,
        }
    }

    /// INSERT while a field types; else the region's own, or the one it was switched to.
    pub fn key_mode(&self, app: &AppState) -> KeyMode {
        let finding = self.session.find.as_ref().is_some_and(|one| one.typing)
            || crate::input::slashed(self, app).is_some();
        let field = crate::input::field_typed(self, app);
        let lined = self.on_line();
        if lined || finding || field {
            let normal = crate::input::input_of(self, app).is_some_and(|one| one.normal());
            return if normal {
                KeyMode::Normal
            } else {
                KeyMode::Insert
            };
        }
        let here = (self.focus, self.region(app));
        match self.switched {
            Some((at, mode)) if at == here => mode,
            _ => here.1.first(),
        }
    }

    /// The region that has the keys put in `mode` until they leave it.
    pub fn switch_mode(&mut self, app: &AppState, mode: KeyMode) {
        let here = (self.focus, self.region(app));
        self.switched = (mode != here.1.first()).then_some((here, mode));
    }

    /// The switch dropped once the keys left the region it was made in.
    pub(crate) fn kept_mode(&mut self, app: &AppState) {
        let here = (self.focus, self.region(app));
        if self.switched.is_some_and(|(at, _)| at != here) {
            self.switched = None;
        }
    }

    fn listing_resources(&self) -> bool {
        let held = &self.session.resources;
        self.session.view.kube() && held.showing.is_none() && !held.typing
    }
}

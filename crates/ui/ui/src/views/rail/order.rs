//! The rail's order: each section as the user sorted it.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::Section;

use super::RailUi;

/// The sections folded to their heading.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shut {
    active: bool,
    paused: bool,
}

impl Shut {
    pub fn holds(self, section: Section) -> bool {
        match section {
            Section::Active => self.active,
            Section::Paused => self.paused,
        }
    }

    pub fn toggle(&mut self, section: Section) {
        match section {
            Section::Active => self.active = !self.active,
            Section::Paused => self.paused = !self.paused,
        }
    }
}

/// One line of the rail's list.
pub(crate) enum Entry<'a> {
    /// A section's heading and how many sessions stand at its top level.
    Heading(Section, usize),
    Session(&'a Open),
}

/// The rail's lines: a heading over each section that holds sessions, or over both while
/// `dragging`; a shut section its heading alone.
pub(crate) fn entries<'a>(app: &'a AppState, dragging: bool, rail: &RailUi) -> Vec<Entry<'a>> {
    let shut = rail.shut;
    let mut out = Vec::new();
    for section in Section::ALL {
        let tops = app.session.in_section(section);
        if tops.is_empty() && !dragging {
            continue;
        }
        out.push(Entry::Heading(section, tops.len()));
        if shut.holds(section) {
            continue;
        }
        out.extend(tops.into_iter().map(Entry::Session));
    }
    out
}

/// Every session the rail shows, in the order drawn.
pub(crate) fn shown<'a>(app: &'a AppState, rail: &RailUi) -> Vec<&'a Open> {
    entries(app, false, rail)
        .into_iter()
        .filter_map(|entry| match entry {
            Entry::Heading(..) => None,
            Entry::Session(open) => Some(open),
        })
        .collect()
}

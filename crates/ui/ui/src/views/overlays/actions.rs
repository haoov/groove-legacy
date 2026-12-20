//! What a menu offers, and where it is drawn.

use crate::Of;

mod act;
mod pane;
mod picked;
pub use act::Act;
pub(crate) use pane::MenuPane;
pub use pane::draw;
pub use picked::picked;

/// The actions of one open file's tab.
pub const TAB: [Act; 3] = [Act::Close, Act::CloseOthers, Act::CloseAll];

/// What the lines under a click offer.
pub const LINE: [Act; 1] = [Act::Ask];

/// The actions of one path of the explorer.
pub const PATH: [Act; 5] = [
    Act::NewFile,
    Act::NewDirectory,
    Act::Rename,
    Act::Copy,
    Act::Delete,
];

/// The actions of one file of the explorer: open in split first.
pub const FILE: [Act; 6] = [
    Act::OpenSplit,
    Act::NewFile,
    Act::NewDirectory,
    Act::Rename,
    Act::Copy,
    Act::Delete,
];

/// The actions of a session's row, by the section it stands in.
pub const ACTIVE: [Act; 3] = [Act::Pause, Act::MoveToTop, Act::Close];
pub const PAUSED: [Act; 3] = [Act::Resume, Act::MoveToTop, Act::Close];

/// The actions a menu of fixed rows offers; none for a menu whose rows come with it.
fn acts(of: &Of) -> &'static [Act] {
    match of {
        Of::Tab { .. } | Of::Object(_) => &TAB,
        Of::Line { .. } => &LINE,
        Of::Path { dir: false, .. } => &FILE,
        Of::Path { .. } => &PATH,
        Of::Session { section, .. } => match section {
            Some(groove_types::Section::Active) => &ACTIVE,
            Some(groove_types::Section::Paused) => &PAUSED,
            None => &[],
        },
        Of::Resource { .. }
        | Of::Mapping(_)
        | Of::Hues(_)
        | Of::LogRanges
        | Of::Listing(_)
        | Of::Job { .. }
        | Of::Changed { .. }
        | Of::Logs
        | Of::Board(_)
        | Of::Acts
        | Of::Models { .. } => &[],
    }
}

pub fn rows(of: &Of) -> Vec<&str> {
    match of {
        Of::Resource {
            shells,
            writes,
            offered,
            ..
        } => {
            let mut rows: Vec<&str> = shells.iter().map(|one| one.label.as_str()).collect();
            rows.extend(writes.iter().map(|one| one.write.act()));
            rows.extend(offered.iter().map(|one| one.label.as_str()));
            rows
        }
        Of::Mapping(choices) if choices.options.is_empty() => vec![choices.empty],
        Of::Mapping(choices) => choices.options.iter().map(String::as_str).collect(),
        Of::Hues(_) => groove_types::Hue::ALL
            .iter()
            .map(|one| one.name())
            .collect(),
        Of::LogRanges => crate::views::session::resources::RANGES.to_vec(),
        Of::Job { .. } => vec!["Open the log", "Open the log in split"],
        Of::Logs => vec!["Open the logs in split"],
        Of::Changed { flat: true, .. } => vec!["Open in split", "Show as a tree"],
        Of::Changed { flat: false, .. } => vec!["Open in split", "Show as a list"],
        Of::Listing(true) => vec!["Show as a tree"],
        Of::Listing(false) => vec!["Show as a list"],
        Of::Models { rows, .. } => rows.iter().map(|one| one.label.as_str()).collect(),
        Of::Board(rows) => rows.iter().map(|one| one.label).collect(),
        _ => acts(of).iter().map(|one| one.label()).collect(),
    }
}

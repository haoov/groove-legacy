//! The Kubernetes mode: the kinds of what the session holds, and the list of the one picked.

mod argo;
mod around;
mod health;
mod list;
mod logs;
pub(crate) mod moded;
mod opened;
pub mod pins;
pub(crate) mod scope;
mod scoping;
mod sidebar;
mod tab;
#[cfg(test)]
pub(crate) use tab::sheets_laid;
mod written;

pub use argo::{ArgoUi, Filter};
pub use around::row_link;
pub(crate) use list::ListPane;
pub use list::uids as row_uids;
pub use logs::{LogsUi, ObjectView, RANGES, first as first_container, log_key};
pub(crate) use moded::object_band;
pub use opened::{Link, Opened, Opens, Section};
pub use scope::{ResourcesUi, WHOLE_MARK, WHOLE_NAME, contexts, kind, wants};
pub use scoping::{How, ScopeLine, Scoping, choose, lines as scope_lines};
pub use sidebar::served;
pub(crate) use tab::ObjectPane;
pub use tab::{due as tab_due, gridded, object_views, schema_key, wants as tab_wants};
pub use written::{Write, Written, desired};

use groove_controllers::{Command, cluster};

/// Nothing while `reader` holds what it wants; else let go of all it holds and take `reads`.
fn leases(reader: &str, same: bool, reads: impl Iterator<Item = Command>) -> Vec<Command> {
    if same {
        return Vec::new();
    }
    let release = cluster::Command::Release {
        reader: reader.into(),
    };
    std::iter::once(Command::Cluster(release))
        .chain(reads)
        .collect()
}

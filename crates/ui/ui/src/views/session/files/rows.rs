//! What a changed file's row reads in: its git letter's colour.

use groove_types::FileStatus;
use groove_ui_kit::base::style::Role;

/// The colour of a file's status letter.
pub(crate) fn status_role(status: FileStatus) -> Role {
    match status {
        FileStatus::Added | FileStatus::Untracked => Role::Ok,
        FileStatus::Modified => Role::Warn,
        FileStatus::Deleted => Role::Bad,
        FileStatus::Renamed => Role::Accent,
        FileStatus::Unchanged => Role::Ghost,
    }
}

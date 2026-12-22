//! What a worktree's MR looks like in one line: its number, its checks, its notes.

use groove_types::{CiState, MrState, ReviewState};

use groove_ui_kit::base::style::Role;

pub fn review_said(review: ReviewState) -> (&'static str, Role) {
    match review {
        ReviewState::Approved => ("approved", Role::Ok),
        ReviewState::Commented => ("comments", Role::Attention),
        ReviewState::ChangesRequested => ("changes", Role::Bad),
        ReviewState::Requested => ("review", Role::Attention),
    }
}

/// The run as `ci` in its state's colour.
pub(crate) fn ci_said(ci: CiState) -> (&'static str, Role) {
    let role = match ci {
        CiState::Success => Role::Ok,
        CiState::Failed => Role::Bad,
        CiState::Running | CiState::Pending => Role::Attention,
        CiState::Canceled | CiState::Skipped | CiState::Unknown => Role::Ghost,
    };
    ("ci", role)
}

/// The colour an MR's own state carries.
pub(crate) fn of_state(state: MrState) -> Role {
    match state {
        MrState::Open => Role::Working,
        MrState::Merged => Role::Merged,
        MrState::Closed => Role::Ghost,
    }
}

/// The badge an MR that is no longer open carries in place of its review and its run.
pub(crate) fn ended(state: MrState) -> Option<(&'static str, Role)> {
    match state {
        MrState::Open => None,
        MrState::Merged => Some(("merged", Role::Merged)),
        MrState::Closed => Some(("closed", Role::Ghost)),
    }
}

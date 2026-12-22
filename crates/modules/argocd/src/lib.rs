//! Argo CD's API paths and bodies, parsed, and the token the argocd CLI keeps after its SSO login.

mod drift;
mod login;
mod revision;
mod sync;
mod tree;
mod windows;

#[cfg(test)]
mod tests;

pub use drift::{Drifted, drift, drift_path};
pub use login::{REFRESH, Token, config_path, token_of};
pub use revision::{revision, revision_path};
pub use sync::{Resource, refresh_path, sync_body, sync_path, taken};
pub use tree::{SERVER_LABEL, health, streamed, tree_path};
pub use windows::{windows, windows_path};

/// What Argo CD said, by the first line of its body.
pub(crate) fn first_line(body: &str) -> String {
    body.lines().next().unwrap_or_default().to_string()
}

/// A body that is not the JSON asked for, refused on its first line.
pub(crate) fn refused(body: &str) -> groove_types::Error {
    groove_types::Error::invalid(first_line(body))
}

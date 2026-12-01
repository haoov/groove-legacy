//! Argo CD read and synced from its own API, on the token the argocd CLI keeps after its SSO login.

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

/// `text` percent-encoded for one path segment or query value.
pub(crate) fn segment(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte))
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

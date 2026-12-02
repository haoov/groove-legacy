//! argocd-server on the hub, reached through the API server's service proxy on the argocd CLI's login.

mod client;
mod once;

#[cfg(test)]
mod tests;

pub use client::{ArgoApp, Opened, Treed, login_refused, only};
pub use once::{
    ArgoSync, argo_refresh_once, argo_revision_once, argo_sync_once, argo_windows_once,
};

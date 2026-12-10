//! The sandbox every Bash command of the agent runs in: no cluster credentials, listed hosts only.

use std::path::Path;

/// The hosts every sandboxed command reaches, beside the config's own.
const HOSTS: [&str; 6] = [
    "github.com",
    "*.github.com",
    "*.githubusercontent.com",
    "crates.io",
    "*.crates.io",
    "registry.npmjs.org",
];

/// The credential directories a sandboxed command never reads.
const HIDDEN: [&str; 3] = [".kube", ".config/argocd", ".aws"];

/// The `--settings` JSON: the sandbox on, no command outside it.
pub(crate) fn settings(home: &Path, extra: &[String]) -> String {
    let mut hosts: Vec<String> = HOSTS.iter().map(|one| one.to_string()).collect();
    hosts.extend(extra.iter().filter(|one| !one.trim().is_empty()).cloned());
    let hidden: Vec<String> = HIDDEN
        .iter()
        .map(|one| home.join(one).to_string_lossy().into_owned())
        .collect();
    let settings = serde_json::json!({
        "sandbox": {
            "enabled": true,
            "allowUnsandboxedCommands": false,
            "failIfUnavailable": true,
            "filesystem": { "denyRead": hidden },
            "network": { "allowedDomains": hosts },
        }
    });
    settings.to_string()
}

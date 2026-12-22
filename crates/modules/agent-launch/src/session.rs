//! The uuid a launch gives the agent, derived from the session.

use std::path::{Path, PathBuf};

use groove_types::Session;

use crate::Paths;

/// Namespace for the per-session Claude UUIDs. Changing it orphans every resumable session.
const NAMESPACE: uuid::Uuid = uuid::uuid!("6f3d8a1c-2b7e-4f5a-9c0d-1e2f3a4b5c6d");

/// One Claude conversation per Groove session, derived from its id.
pub(crate) fn thread_of(session_id: &str) -> String {
    uuid::Uuid::new_v5(&NAMESPACE, session_id.as_bytes()).to_string()
}

fn io(e: std::io::Error) -> groove_types::Error {
    groove_types::Error::new(groove_types::ErrorKind::Io, e.to_string())
}

const NAMES: [&str; 4] = ["prompt.md", "settings.json", "hooks.curl", "mcp.json"];

/// The session's launch files taken away; one already gone is no error.
pub async fn forget(launch_dir: &Path, session_id: &str) -> groove_types::Result<()> {
    for name in NAMES {
        match tokio::fs::remove_file(launch_dir.join(format!("{session_id}.{name}"))).await {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(io(e)),
            _ => {}
        }
    }
    Ok(())
}

/// The transcript the session's conversation is written to, once it has one.
pub async fn transcript(home: &Path, cwd: &Path, session_id: &str) -> Option<PathBuf> {
    let file = transcript_file(home, cwd, session_id);
    crate::is_file(&file).await.then_some(file)
}

/// Where the session's conversation is written, whether or not it is yet.
pub fn transcript_file(home: &Path, cwd: &Path, session_id: &str) -> PathBuf {
    session_file(home, cwd, &thread_of(session_id))
}

/// `--session-id` on the first launch, `--resume` once Claude has a file for it.
pub(crate) async fn identity_args(session: &Session, paths: &Paths<'_>) -> Vec<String> {
    let uuid = thread_of(session.id.as_str());
    let flag = if crate::is_file(&session_file(paths.home, paths.cwd, &uuid)).await {
        "--resume"
    } else {
        "--session-id"
    };
    vec![flag.to_string(), uuid]
}

/// `~/.claude/projects/<cwd with every non-alphanumeric as ->/<uuid>.jsonl`.
pub(crate) fn session_file(home: &Path, cwd: &Path, uuid: &str) -> PathBuf {
    let encoded: String = cwd
        .to_string_lossy()
        .trim_end_matches('/')
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    home.join(".claude")
        .join("projects")
        .join(encoded)
        .join(format!("{uuid}.jsonl"))
}

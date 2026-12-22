//! The bash Groove owns: an rc that sources the user's files, then marks each command.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Result;

/// Marks the prompt, the line, its output, its exit code and the folder; installed last.
const HOOK: &str = include_str!("groove.bash");

/// What Groove's bash reads before its hook.
pub struct Rc<'a> {
    /// Source `~/.bashrc` first.
    pub bashrc: bool,
    /// The user's file for Groove's shell, sourced when it exists.
    pub own: &'a Path,
}

/// The program and arguments of Groove's bash, its rc written into `dir`.
pub async fn bash(dir: &Path, rc: Rc<'_>) -> Result<(String, Vec<String>)> {
    let file = dir.join("groove.bash");
    let mut text = String::new();
    if rc.bashrc {
        text.push_str("[ -f ~/.bashrc ] && . ~/.bashrc\n");
    }
    let own = quoted(&rc.own.display().to_string());
    text.push_str(&format!("[ -f {own} ] && . {own}\n"));
    text.push_str(HOOK);
    tokio::fs::create_dir_all(dir).await?;
    static WRITES: AtomicU64 = AtomicU64::new(0);
    let next = WRITES.fetch_add(1, Ordering::Relaxed);
    let staged = dir.join(format!(".groove.bash.{}.{next}", std::process::id()));
    tokio::fs::write(&staged, text).await?;
    tokio::fs::rename(&staged, &file).await?;
    let args = vec!["--rcfile".into(), file.display().to_string(), "-i".into()];
    Ok(("bash".into(), args))
}

/// `text` in single quotes, safe for any path.
fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

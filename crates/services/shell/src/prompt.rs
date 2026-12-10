//! The prompt line of Groove's shell, computed by Groove and the same in any shell.

use std::ffi::OsStr;
use std::path::Path;

use groove_types::Prompt;

/// What the line is made from: the user, the home, and what the shell last reported.
pub struct Reported<'a> {
    pub user: &'a str,
    pub home: &'a Path,
    pub cwd: Option<&'a str>,
    pub kubeconfig: Option<&'a str>,
}

/// The user, the folder's last part, and the kube context the shell's kubeconfig makes current.
pub async fn prompt(at: Reported<'_>) -> Prompt {
    let paths = groove_contexts::paths(at.kubeconfig.map(OsStr::new), at.home);
    Prompt {
        user: at.user.to_string(),
        dir: dir(at.cwd, at.home),
        kube: groove_contexts::current(&paths).await,
    }
}

/// `~` at home, `/` at the root, else the folder's own name.
fn dir(cwd: Option<&str>, home: &Path) -> String {
    let Some(cwd) = cwd.map(Path::new).filter(|one| *one != home) else {
        return "~".into();
    };
    match cwd.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => cwd.display().to_string(),
    }
}

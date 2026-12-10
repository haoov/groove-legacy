//! One launch of `claude`: its session, prompt and skills, and the loopback's MCP config.

mod files;
mod loopback;
mod prompt;
mod sandbox;
mod session;

#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use crate::prompt::core_prompt;
use groove_exec::pty::PtySpec;
use groove_types::{Result, Session};
pub use loopback::Tools;
pub use session::{forget, transcript, transcript_file};

/// Where a launch reads and writes.
pub struct Paths<'a> {
    /// `$HOME`, where Claude keeps its sessions.
    pub home: &'a Path,
    /// Where the launch files go, private to the user.
    pub launch_dir: &'a Path,
    /// The agent's working directory.
    pub cwd: &'a Path,
    /// The team's shared facts, when the shared repo holds them.
    pub knowledge: Option<&'a Path>,
    /// The config's `sandbox_hosts`.
    pub hosts: &'a [String],
}

/// The tools the agent never runs itself: it reads clusters through `kube`, Groove reads alerts.
const DENIED: [&str; 8] = [
    "Bash(kubectl:*)",
    "Bash(k9s:*)",
    "Bash(kubectx:*)",
    "Bash(kubens:*)",
    "Bash(inc:*)",
    "Bash(argocd:*)",
    "Read(~/.kube/**)",
    "Read(~/.config/argocd/**)",
];

/// Every helm subcommand but `template`, with their aliases and the plugins that write;
/// `helm -` refuses a flag written before the subcommand.
const HELM: [&str; 40] = [
    "-",
    "completion",
    "create",
    "dependency",
    "dep",
    "dependencies",
    "env",
    "get",
    "help",
    "history",
    "hist",
    "install",
    "lint",
    "list",
    "ls",
    "package",
    "plugin",
    "pull",
    "fetch",
    "push",
    "registry",
    "repo",
    "rollback",
    "search",
    "show",
    "inspect",
    "status",
    "test",
    "uninstall",
    "un",
    "delete",
    "del",
    "upgrade",
    "verify",
    "version",
    "diff",
    "secrets",
    "mapkubeapis",
    "2to3",
    "cm-push",
];

/// Each rule `--disallowedTools` takes.
fn denied() -> impl Iterator<Item = String> {
    let helm = HELM.iter().map(|one| format!("Bash(helm {one}:*)"));
    DENIED.iter().map(|one| one.to_string()).chain(helm)
}

/// The command line, ready to spawn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub cwd: PathBuf,
}

impl Launch {
    pub async fn plan(
        session: &Session,
        paths: &Paths<'_>,
        plugin_dirs: &[PathBuf],
        tools: Option<&Tools>,
    ) -> Result<Self> {
        let files = files::LaunchDir::new(paths.launch_dir, session.id.as_str());
        let mut args = session::identity_args(session, paths).await;
        if let Some(tools) = tools {
            args.extend(tools.args(&files).await?);
        }
        args.push("--settings".into());
        let sandboxed = sandbox::settings(paths.home, paths.hosts);
        args.push(files.write("settings.json", &sandboxed).await?);
        args.push("--disallowedTools".into());
        args.extend(denied());
        args.push("--append-system-prompt-file".into());
        let prompt = core_prompt(session, paths.knowledge);
        args.push(files.write("prompt.md", &prompt).await?);
        for dir in plugin_dirs {
            args.push("--plugin-dir".into());
            args.push(dir.to_string_lossy().into_owned());
        }
        let mut env = env();
        env.push(("KUBECONFIG".into(), "/dev/null".into()));
        Ok(Self {
            program: claude_bin(paths.home).await,
            args,
            env,
            cwd: paths.cwd.to_path_buf(),
        })
    }

    /// The same, headless: messages in and records out as stream-json, tool permissions asked on that stream.
    pub fn streamed(mut self) -> Self {
        let flags = [
            "-p",
            "--input-format",
            "stream-json",
            "--output-format",
            "stream-json",
        ];
        let flags = flags
            .into_iter()
            .chain(["--verbose", "--permission-prompt-tool", "stdio"]);
        self.args.extend(flags.map(str::to_string));
        self
    }
}

/// `claude auth login` in `home`, for a terminal the user signs in on.
pub async fn login(home: &Path, cols: u16, rows: u16) -> PtySpec {
    PtySpec {
        program: claude_bin(home).await,
        args: vec!["auth".into(), "login".into()],
        cwd: home.to_path_buf(),
        env: env(),
        rows,
        cols,
    }
}

/// `~/.local/bin/claude`, then the system paths, then whatever `PATH` finds.
pub async fn claude_bin(home: &Path) -> String {
    let local = home.join(".local/bin/claude");
    let system = ["/usr/local/bin/claude", "/usr/bin/claude"].map(PathBuf::from);
    for one in std::iter::once(local).chain(system) {
        if is_file(&one).await {
            return one.to_string_lossy().into_owned();
        }
    }
    "claude".to_string()
}

pub(crate) async fn is_file(path: &Path) -> bool {
    tokio::fs::metadata(path)
        .await
        .is_ok_and(|one| one.is_file())
}

/// No MCP idle timeout, a 24h cap on a tool call, and artifacts on, which `-p` leaves off.
fn env() -> Vec<(String, String)> {
    vec![
        ("CLAUDE_CODE_MCP_TOOL_IDLE_TIMEOUT".into(), "0".into()),
        ("MCP_TOOL_TIMEOUT".into(), "86400000".into()),
        ("CLAUDE_CODE_ARTIFACT".into(), "1".into()),
    ]
}

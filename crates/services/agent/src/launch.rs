//! Starting an agent for a session, headless on its stream.

use std::path::{Path, PathBuf};

use groove_agent_launch::{Launch, Paths, Tools};
use groove_mcp::Server;
use groove_types::{Error, Session};

/// Where a launch reads and writes, from the app's environment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchPaths {
    pub home: PathBuf,
    pub launch_dir: PathBuf,
    pub plugin_dirs: Vec<PathBuf>,
    /// The team's shared facts, when the shared repo holds them.
    pub knowledge: Option<PathBuf>,
    /// The config's `sandbox_hosts`.
    pub hosts: Vec<String>,
    /// The loopback the agent asks its tools of, when one is listening.
    pub tools: Option<Server>,
}

/// Plans the command line and spawns it headless, `prompt` its first message.
pub async fn launch(
    session: &Session,
    paths: &LaunchPaths,
    cwd: &Path,
    hooks: crate::StreamHooks,
    prompt: Option<&str>,
) -> Result<crate::Stream, Error> {
    let launch = planned(session, paths, cwd).await?;
    let stream = crate::Stream::spawn(launch.streamed(), hooks).await?;
    if let Some(prompt) = prompt {
        stream.say(prompt)?;
    }
    Ok(stream)
}

async fn planned(session: &Session, paths: &LaunchPaths, cwd: &Path) -> Result<Launch, Error> {
    let at = Paths {
        home: &paths.home,
        launch_dir: &paths.launch_dir,
        cwd,
        knowledge: paths.knowledge.as_deref(),
        hosts: &paths.hosts,
    };
    Launch::plan(
        session,
        &at,
        &paths.plugin_dirs,
        loopback(paths, session).as_ref(),
    )
    .await
}

/// Every session asks its tools on its own stream.
pub(crate) fn loopback(paths: &LaunchPaths, session: &Session) -> Option<Tools> {
    let tools = paths.tools.as_ref()?;
    Some(Tools {
        sse_url: tools.sse_url(session.id.as_str()),
        token: tools.token(session.id.as_str()),
    })
}

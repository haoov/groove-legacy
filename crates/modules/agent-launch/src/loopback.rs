//! The app's MCP server as the agent reaches it, and the token that names the session.

use crate::files::LaunchDir;
use groove_types::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tools {
    pub sse_url: String,
    pub token: String,
}

impl Tools {
    /// `--mcp-config`, through a file that keeps the token off the command line.
    pub(crate) async fn args(&self, files: &LaunchDir) -> Result<Vec<String>> {
        let config = files.write("mcp.json", &self.mcp_config()).await?;
        Ok(vec!["--mcp-config".into(), config])
    }

    /// The server name is the agent's tool prefix, `mcp__groove__*`.
    fn mcp_config(&self) -> String {
        serde_json::json!({
            "mcpServers": {
                "groove": {
                    "type": "sse",
                    "url": self.sse_url,
                    "headers": { "Authorization": format!("Bearer {}", self.token) }
                }
            }
        })
        .to_string()
    }
}

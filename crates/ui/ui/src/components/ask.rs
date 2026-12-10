//! How a write the agent asks reads, on the rail and on the review band.

/// `asks to commit`: what a write does.
pub(crate) fn asks_to(op: &str) -> String {
    format!(
        "asks to {}",
        groove_controllers::agent_service::tools::verb(op)
    )
}

//! What a reviewed cluster write says to the user: its verb and its whole text.

use serde_json::Value;

/// The verb the rail puts after "asks to".
pub fn verb(tool: &str) -> &'static str {
    if tool == crate::APPLY_EDIT {
        return "apply edit to a cluster object";
    }
    crate::named(tool).map_or("write", |one| one.verb)
}

/// Everything the write carries that the user reads before deciding on it.
pub fn said(tool: &str, arguments: &Value) -> String {
    let said = |name: &str| arguments[name].as_str().unwrap_or_default().to_string();
    let body = match tool {
        "kube_exec" => said("shown"),
        _ => said("diff"),
    };
    joined(&said("target"), &body)
}

fn joined(head: &str, body: &str) -> String {
    match body.is_empty() {
        true => head.to_string(),
        false => format!("{head}\n\n{body}"),
    }
}

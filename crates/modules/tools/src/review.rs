//! The review an agent drafts for the user to post: Groove keeps it, nothing reaches the forge.

use crate::{Tool, takes, text, worktree};

/// The draft the MR tab shows over someone else's MR.
pub(crate) fn write_review() -> Tool {
    Tool {
        name: "write_review",
        description: "Draft the review of the worktree's MR, over the last draft. Groove keeps \
             it for the user, who edits it and posts it; nothing reaches the forge, so it runs \
             at once. Call it once, from the groove:co-review skill."
            .to_string(),
        schema: takes(
            &["worktree_id", "verdict", "says", "findings"],
            vec![
                worktree(),
                (
                    "verdict",
                    serde_json::json!({
                        "type": "string",
                        "enum": ["approve", "comment", "request_changes"],
                        "description": "What the review decides.",
                    }),
                ),
                (
                    "says",
                    text("What the review says as a whole, a few sentences."),
                ),
                (
                    "findings",
                    serde_json::json!({
                        "type": "array",
                        "description": "Each real problem, on the line of the new side it is about.",
                        "items": {
                            "type": "object",
                            "required": ["path", "line", "body"],
                            "properties": {
                                "path": { "type": "string" },
                                "line": { "type": "integer" },
                                "body": { "type": "string", "description": "A Conventional Comment." },
                            },
                        },
                    }),
                ),
            ],
        ),
        writes: false,
        verb: "draft the review",
        subject: &["verdict"],
    }
}

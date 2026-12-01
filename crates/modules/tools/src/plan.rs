//! The session's plan: the agent reads it and changes it at once, with no human deciding first.

use crate::{Tool, nothing, takes, text};

pub(crate) fn all() -> Vec<Tool> {
    vec![get_plan(), update_plan()]
}

fn get_plan() -> Tool {
    Tool {
        name: "get_plan",
        description: "This session's plan: RESUME's summary, then each step with its id, \
             whether it is open, at work or done, and who changed it last."
            .to_string(),
        schema: nothing(),
        writes: false,
        verb: "read",
        subject: &[],
    }
}

fn update_plan() -> Tool {
    Tool {
        name: "update_plan",
        description: "Change this session's plan, which the user sees on the Overview and \
             edits too. Groove keeps it; nothing leaves the machine, so it runs at once. Add \
             a step before another with `before`, else at the end. Keep one step at work \
             with `start`; tick a step once it is finished. The ops apply in order, all or \
             none. Pass `summary` only from the groove:resume skill. Answers the plan after."
            .to_string(),
        schema: takes(&["ops"], vec![("ops", ops()), ("summary", summary())]),
        writes: false,
        verb: "update the plan",
        subject: &[],
    }
}

fn ops() -> serde_json::Value {
    serde_json::json!({
        "type": "array",
        "description": "The changes, in order. Ids come from get_plan, or from the answer of \
             the call that added the step.",
        "items": {
            "type": "object",
            "required": ["op"],
            "properties": {
                "op": {
                    "type": "string",
                    "enum": ["add", "tick", "untick", "start", "edit", "move", "remove"],
                },
                "id": { "type": "integer", "description": "The step, for every op but add." },
                "text": { "type": "string", "description": "A few words, for add and edit." },
                "before": {
                    "type": "integer",
                    "description": "For add and move: the step it goes before; the end without.",
                },
            },
        },
    })
}

fn summary() -> serde_json::Value {
    text("One or two sentences: where the session stands. From groove:resume only.")
}

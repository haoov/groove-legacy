//! What the agent writes of Groove's own state: no human decides on it first.

use crate::{Tool, strings, takes, text};

/// The resume the session's Overview shows.
pub(crate) fn write_resume() -> Tool {
    Tool {
        name: "write_resume",
        description: "Write where this session stands on its Overview, over the last resume. \
             Groove keeps it; nothing leaves the machine, so it runs at once. Call it once, \
             from the groove:resume skill. Each item a few words."
            .to_string(),
        schema: takes(
            &["summary", "done", "needs_you", "next"],
            vec![
                (
                    "summary",
                    text("One or two sentences: where the session stands."),
                ),
                ("done", strings("What is finished, one item each.")),
                (
                    "needs_you",
                    strings(
                        "What waits on the user: a question, a failing check, an MR thread \
                         to answer, an approval. Empty when nothing waits.",
                    ),
                ),
                ("next", strings("The next step, or a short list of them.")),
            ],
        ),
        writes: false,
        verb: "write the resume",
        subject: &["summary"],
    }
}

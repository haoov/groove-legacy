//! A command the agent proposes for the user to run in their terminal.

use crate::{Tool, takes, text};

pub(crate) fn propose_command() -> Tool {
    Tool {
        name: "propose_command",
        description: "Propose a shell command for the user to run with their own rights, in \
             their terminal: a read on a cluster you cannot reach, a tool you have no access to. \
             Nothing runs now. The user sees it in the conversation and runs it, edits it first, \
             or drops it. Do not wait for it: once a run of it ends, its output comes back to \
             you on its own as their message."
            .to_string(),
        schema: takes(
            &["line"],
            vec![
                ("line", text("The command line, as typed at a bash prompt.")),
                (
                    "reason",
                    text("One short line on what the output tells you."),
                ),
            ],
        ),
        writes: false,
        verb: "propose a command",
        subject: &["line"],
    }
}

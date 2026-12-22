//! A command the agent proposes: shown in the conversation for the user to run, edit or drop,
//! answered at once.

use groove_agent_service::Call;

use crate::AppState;

const PROPOSED: &str = "The user sees the command in the conversation, with RUN, EDIT \
     and DROP. RUN and EDIT type it into their terminal after `>>`: once it ends, its output \
     comes back to you on its own as their message. Do not wait for it.";

/// The line answered; the conversation's card is the proposal, nothing runs.
pub(super) fn propose(state: &mut AppState, call: Call) {
    let line = call.text("line").unwrap_or_default().trim().to_string();
    if line.is_empty() {
        return call.reply.failed("propose_command needs a line");
    }
    let session = super::session(&call);
    if state.session.get(&session).is_none() {
        return call.reply.failed(super::NO_SESSION);
    }
    call.reply.said(PROPOSED);
}

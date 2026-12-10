//! An agent's activity and the attention class it falls in.

use crate::{AgentStatus, AttentionClass, SessionActivity, Timestamp};

fn activity(status: AgentStatus) -> SessionActivity {
    SessionActivity {
        status,
        changed_at: Timestamp::new(0),
        seen_at: None,
    }
}

#[test]
fn the_attention_class_follows_asks_then_status() {
    assert_eq!(
        activity(AgentStatus::Working).class(false),
        AttentionClass::Moving
    );
    assert_eq!(
        activity(AgentStatus::Idle).class(false),
        AttentionClass::Quiet
    );
    assert_eq!(
        activity(AgentStatus::Done { seen: false }).class(false),
        AttentionClass::ActWhenYouLook
    );
    assert_eq!(
        activity(AgentStatus::Done { seen: true }).class(false),
        AttentionClass::Quiet
    );
    assert_eq!(
        activity(AgentStatus::Exited { code: 1 }).class(false),
        AttentionClass::NeedsYou
    );
    let asked = activity(AgentStatus::Working);
    assert_eq!(asked.class(true), AttentionClass::NeedsYou);
}

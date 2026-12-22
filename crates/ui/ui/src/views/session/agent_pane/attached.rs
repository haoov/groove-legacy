//! A terminal's command sent to the agent: read back out of its `shell` fence as a chip of its
//! line, how it ended and how much it printed.

use groove_types::{FENCE_CLOSE as CLOSE, FENCE_OPEN as OPEN};

/// A command as the conversation shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chip {
    pub line: String,
    pub exit: Option<i32>,
    pub lines: usize,
}

/// The commands a message opens with, and the words after them.
pub(crate) fn parsed(text: &str) -> (Vec<Chip>, &str) {
    let mut rest = text;
    let mut chips = Vec::new();
    while let Some(after) = rest.strip_prefix(OPEN) {
        let Some((head, body)) = after.split_once('\n') else {
            break;
        };
        let Some(line) = body.lines().next().and_then(|one| one.strip_prefix("$ ")) else {
            break;
        };
        let Some(end) = body.find(CLOSE) else {
            break;
        };
        let read = |name: &str| attribute(head, name);
        chips.push(Chip {
            line: line.to_string(),
            exit: read("exit").and_then(|one| one.parse().ok()),
            lines: read("lines").and_then(|one| one.parse().ok()).unwrap_or(0),
        });
        rest = body[end + CLOSE.len()..].trim_start_matches('\n');
    }
    (chips, rest)
}

/// `exit=101` in a fence's head.
fn attribute<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    let wanted = format!("{name}=");
    head.split_whitespace()
        .find_map(|one| one.strip_prefix(wanted.as_str()))
}

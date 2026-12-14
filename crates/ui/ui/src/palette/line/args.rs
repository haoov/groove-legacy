//! A command's arguments on the `:` line: each word answers its flow's next question.

use groove_controllers::AppState;
use groove_types::SessionId;

use super::super::{Action, CLONE, Entry, Flow, Prompt, Run};
use super::Row;

/// The flow each word answers in turn; none when a word fits no option or no question is left.
pub(super) fn answered(app: &AppState, action: Action, words: &[String]) -> Option<Flow> {
    let session = app.session.selected.clone();
    let session =
        session.or_else(|| (action == Action::ForceDelete).then(|| SessionId::new("")))?;
    let mut flow = Flow::new(action, session);
    for (at, word) in words.iter().enumerate() {
        let prompt = flow.prompt(app)?;
        if last_free(&flow, app, &prompt) {
            flow.answer(words[at..].join(" "));
            return Some(flow);
        }
        flow.answer(fit(&prompt, word)?);
    }
    Some(flow)
}

/// The flow with every question answered, those that allow none left empty.
pub(super) fn complete(app: &AppState, action: Action, words: &[String]) -> Option<Flow> {
    let mut flow = answered(app, action, words)?;
    while let Some(prompt) = flow.prompt(app) {
        if !prompt.allow_empty {
            return None;
        }
        flow.answer(String::new());
    }
    Some(flow)
}

/// The options of the question the words reached, those the word typed on finds.
pub(super) fn rows(
    app: &AppState,
    (entry, words): (&Entry, &[String]),
    (head, partial): (&str, &str),
) -> Vec<Row> {
    let Run::Flow(action) = entry.run else {
        return Vec::new();
    };
    let Some(prompt) = answered(app, action, words).and_then(|one| one.prompt(app)) else {
        return Vec::new();
    };
    let typed = partial.to_lowercase();
    let options = prompt
        .options
        .iter()
        .map(|(label, value)| (token(label, value), label));
    options
        .filter(|(token, label)| {
            let found = |one: &str| one.to_lowercase().contains(&typed);
            found(token) || found(label)
        })
        .map(|(token, label)| Row {
            detail: match *label == token {
                true => prompt.label.to_string(),
                false => label.clone(),
            },
            next: format!("{head}{token} "),
            whole: format!("{head}{token} "),
            name: token,
        })
        .collect()
}

/// A free question with no option, the flow's last: it takes the rest of the line.
fn last_free(flow: &Flow, app: &AppState, prompt: &Prompt) -> bool {
    if !prompt.free || !prompt.options.is_empty() {
        return false;
    }
    let mut after = flow.clone();
    after.answer(String::new());
    after.prompt(app).is_none()
}

/// The value of the option the word names; the word itself for a free question.
fn fit(prompt: &Prompt, word: &str) -> Option<String> {
    let named = |(label, value): &&(String, String)| token(label, value).eq_ignore_ascii_case(word);
    match prompt.options.iter().find(named) {
        Some((_, value)) => Some(value.clone()),
        None if prompt.free => Some(word.to_string()),
        None => None,
    }
}

/// The one word an option is typed as: its label, else its value, else its label joined.
pub(super) fn token(label: &str, value: &str) -> String {
    if value == CLONE {
        return "clone".into();
    }
    let word =
        |one: &str| !one.is_empty() && !one.chars().any(|c| c.is_whitespace() || c.is_control());
    match (word(label), word(value)) {
        (true, _) => label.to_string(),
        (false, true) => value.to_string(),
        _ => label
            .replace(" · ", "/")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-"),
    }
}

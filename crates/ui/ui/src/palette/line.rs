//! The `:` line: Groove's commands as words, `noun verb arguments`, offered as they are typed.

mod args;

use groove_controllers::{AppState, Command};

use super::{Action, Entry, Outcome, Run, entries};

/// One row the line offers: what it shows, and the line Tab and Enter leave.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub name: String,
    pub detail: String,
    /// The line with the row's next word taken.
    pub next: String,
    /// The line with the whole row taken.
    pub whole: String,
}

/// What Enter did: ran a command, or left a longer line to finish.
#[derive(Debug, PartialEq)]
pub enum Entered {
    Ran(Outcome),
    Line(String),
    Nothing,
}

/// The line cut at its last word: the whole words, the flags among them, and the word typed on.
struct Typed<'a> {
    words: Vec<&'a str>,
    flags: Vec<&'a str>,
    partial: &'a str,
    head: &'a str,
}

fn typed(text: &str) -> Typed<'_> {
    let partial: usize = text
        .chars()
        .rev()
        .take_while(|one| !one.is_whitespace())
        .map(char::len_utf8)
        .sum();
    let (head, partial) = text.split_at(text.len() - partial);
    let (flags, words) = head
        .split_whitespace()
        .partition(|one| one.starts_with("--"));
    Typed {
        words,
        flags,
        partial,
        head,
    }
}

/// A path's words, then its flags.
fn split(path: &str) -> (Vec<&str>, Vec<&str>) {
    path.split_whitespace()
        .partition(|one| !one.starts_with("--"))
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

fn starts(word: &str, typed: &str) -> bool {
    word.to_lowercase().starts_with(&typed.to_lowercase())
}

/// The entry the whole words run, flags and all, with the words left for its arguments.
fn reached<'e>(entries: &'e [Entry], typed: &Typed) -> Option<(&'e Entry, Vec<String>)> {
    let mut flags = typed.flags.clone();
    flags.sort_unstable();
    let fits = |entry: &Entry| {
        let (words, mut own) = split(&entry.path);
        own.sort_unstable();
        let n = words.len();
        let here =
            typed.words.len() >= n && typed.words.iter().zip(&words).all(|(a, b)| same(a, b));
        (here && own == flags && n > 0).then_some(n)
    };
    let (entry, n) = entries
        .iter()
        .filter_map(|one| Some((one, fits(one)?)))
        .max_by_key(|(_, n)| *n)?;
    let args = typed.words[n..].iter().map(ToString::to_string).collect();
    Some((entry, args))
}

/// The arguments the line's command waits on, the commands its words begin, else a search.
pub fn rows(app: &AppState, text: &str) -> Vec<Row> {
    let entries = entries(app);
    let typed = typed(text);
    let reached = reached(&entries, &typed);
    let mut out = match &reached {
        Some((entry, args)) => args::rows(app, (entry, args), (typed.head, typed.partial)),
        None => Vec::new(),
    };
    out.extend(begun(&entries, &typed));
    if out.is_empty() && reached.is_none() && !text.trim().is_empty() {
        return searched(entries, text.trim());
    }
    out
}

/// The commands whose path the words begin and the word typed on starts its next word.
fn begun(entries: &[Entry], typed: &Typed) -> Vec<Row> {
    let n = typed.words.len();
    let next = |entry: &Entry| -> Option<String> {
        let (words, flags) = split(&entry.path);
        let begun = n <= words.len() && typed.words.iter().zip(&words).all(|(a, b)| same(a, b));
        if !begun || !typed.flags.iter().all(|one| flags.contains(one)) {
            return None;
        }
        let missing = flags.iter().find(|one| !typed.flags.contains(one));
        let word = words.get(n).or(missing)?;
        starts(word, typed.partial).then(|| word.to_string())
    };
    let named = entries.iter().filter(|one| !one.path.is_empty());
    named
        .filter_map(|entry| {
            let word = next(entry)?;
            Some(Row {
                name: entry.path.clone(),
                detail: entry.label.clone(),
                next: format!("{}{word} ", typed.head),
                whole: format!("{} ", entry.path),
            })
        })
        .collect()
}

/// Every command whose path or label the text finds, the best first.
fn searched(entries: Vec<Entry>, text: &str) -> Vec<Row> {
    let named = entries.into_iter().filter(|one| !one.path.is_empty());
    let found = super::matching(
        named.collect(),
        |one| format!("{} {}", one.path, one.label),
        text,
    );
    found
        .into_iter()
        .map(|entry| Row {
            whole: format!("{} ", entry.path),
            next: format!("{} ", entry.path),
            name: entry.path,
            detail: entry.label,
        })
        .collect()
}

/// Enter: the line run when it is whole, else the chosen row taken whole to finish.
pub fn entered(app: &AppState, text: &str, chosen: usize) -> Entered {
    let entries = entries(app);
    if let Some(outcome) = ran(app, &entries, text) {
        return Entered::Ran(outcome);
    }
    match rows(app, text).into_iter().nth(chosen) {
        Some(row) => Entered::Line(row.whole),
        None => Entered::Nothing,
    }
}

/// What a whole line runs; none while it misses a word.
fn ran(app: &AppState, entries: &[Entry], text: &str) -> Option<Outcome> {
    let text = format!("{text} ");
    let (entry, args) = reached(entries, &typed(&text))?;
    let mut outcome = Outcome::default();
    match entry.run.clone() {
        Run::Flow(action) => {
            let flow = args::complete(app, action, &args)?;
            outcome.commands.extend(flow.command());
        }
        _ if !args.is_empty() => return None,
        Run::Command(command) => outcome.commands.push(command),
        Run::Settings => outcome.settings = true,
        Run::Act(act) => outcome.act = Some(act),
    }
    Some(outcome)
}

/// The listing the line's current argument waits on, with the step it is for.
pub fn refresh(app: &AppState, text: &str) -> Option<((Action, usize), Command)> {
    let entries = entries(app);
    let (entry, args) = reached(&entries, &typed(text))?;
    let Run::Flow(action) = entry.run else {
        return None;
    };
    let flow = args::answered(app, action, &args)?;
    Some(((action, flow.answers.len()), flow.refresh(app)?))
}

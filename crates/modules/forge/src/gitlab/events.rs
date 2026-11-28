//! GitLab's system notes read as events: pushes, reviews asked and given, the rest in its words.

use groove_types::{Happened, MrEvent, Pushed, ReviewState, grouped};

use super::read::{at, nodes, text};

/// Whether a discussion is a system note, which GitLab writes for what happened.
pub(super) fn is_system(discussion: &serde_json::Value) -> bool {
    let first = nodes(&discussion["notes"]).into_iter().next();
    first.is_some_and(|note| note["system"].as_bool().unwrap_or_default())
}

/// Every system note of the MR, oldest first.
pub(super) fn all(mr: &serde_json::Value) -> Vec<MrEvent> {
    let notes = nodes(&mr["discussions"])
        .into_iter()
        .filter(is_system)
        .filter_map(|one| nodes(&one["notes"]).into_iter().next());
    let mut events: Vec<MrEvent> = notes
        .map(|note| MrEvent {
            at: at(&note["createdAt"]).unwrap_or_default(),
            who: text(&note["author"]["username"]),
            what: happened(&text(&note["body"])),
        })
        .collect();
    events.sort_by_key(|one| one.at);
    grouped(events)
}

/// What a system note's body says happened.
pub(crate) fn happened(body: &str) -> Happened {
    let plain = unmarked(body);
    let first = plain.lines().next().unwrap_or_default().trim();
    if first.starts_with("added ") && first.contains("commit") {
        return pushed(body, first);
    }
    if let Some(names) = first.strip_prefix("requested review from ") {
        let names = names.replace(" and ", ", ");
        let each = names
            .split(", ")
            .map(|one| one.trim().trim_start_matches('@'));
        let each = each.filter(|one| !one.is_empty()).map(str::to_string);
        return Happened::ReviewAsked(each.collect());
    }
    match first {
        "approved this merge request" => Happened::Reviewed(ReviewState::Approved),
        "requested changes" => Happened::Reviewed(ReviewState::ChangesRequested),
        _ => Happened::Said(first.to_string()),
    }
}

/// A push: rebased when it brought the target branch's commits, else the commits it added.
fn pushed(body: &str, first: &str) -> Happened {
    let items = listed(body);
    if let Some(onto) = items.iter().find_map(|one| from_branch(one)) {
        return Happened::Rebased(onto);
    }
    let commits: Vec<Pushed> = items.iter().filter_map(|one| commit(one)).collect();
    match commits.is_empty() {
        true => Happened::Said(first.to_string()),
        false => Happened::Pushed(commits),
    }
}

/// GitLab's inline diff marks and HTML tags taken off, its entities read back.
fn unmarked(body: &str) -> String {
    let marks = ["{-", "-}", "{+", "+}"].iter();
    let text = marks.fold(body.to_string(), |text, mark| text.replace(mark, ""));
    let mut out = String::with_capacity(text.len());
    let mut rest = text.as_str();
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        let tag = &rest[at..];
        match tag.find('>').filter(|end| is_tag(&tag[1..*end])) {
            Some(end) => rest = &tag[end + 1..],
            None => {
                out.push('<');
                rest = &tag[1..];
            }
        }
    }
    out.push_str(rest);
    let entities = [
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&amp;", "&"),
    ];
    entities
        .iter()
        .fold(out, |text, (from, to)| text.replace(from, to))
}

/// `li`, `/code`, `span class="x"`: what an HTML tag holds between its brackets.
fn is_tag(inner: &str) -> bool {
    let name = inner.trim_start_matches('/');
    name.chars()
        .next()
        .is_some_and(|one| one.is_ascii_alphabetic())
}

/// Each item of the note's list, in Markdown or in HTML.
fn listed(body: &str) -> Vec<String> {
    let flat = body.replace("<li>", "\n").replace("</li>", "\n");
    let flat = unmarked(&flat);
    let lines = flat
        .lines()
        .map(|one| one.trim().trim_start_matches("* ").trim_start_matches("- "));
    lines
        .filter(|one| one.contains(" - "))
        .map(str::to_string)
        .collect()
}

/// `a1b2...c3d4 - 11 commits from branch `main``: the branch.
fn from_branch(item: &str) -> Option<String> {
    let (_, branch) = item.split_once(" from branch ")?;
    let branch = branch
        .replace("<code>", "")
        .replace("</code>", "")
        .replace('`', "");
    Some(branch.trim().to_string()).filter(|one| !one.is_empty())
}

/// `1a2b3c4d - feat: the subject`.
fn commit(item: &str) -> Option<Pushed> {
    let (sha, subject) = item.split_once(" - ")?;
    let hex = !sha.is_empty() && sha.chars().all(|c| c.is_ascii_hexdigit());
    hex.then(|| Pushed {
        sha: sha.chars().take(8).collect(),
        subject: subject.trim().to_string(),
    })
}

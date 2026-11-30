//! A new file's line placed in the MR's diff: the old file's number for it, which GitLab needs
//! to place a note on a line the MR did not change.

use groove_types::Repo;

use super::mr_url;

pub(super) fn url(host: &str, repo: &Repo, number: &str) -> String {
    format!("{}/diffs?per_page=100", mr_url(host, repo, number))
}

/// The diff of the file at `path` among the MR's diffs.
pub(super) fn diff_of<'a>(diffs: &'a serde_json::Value, path: &str) -> Option<&'a str> {
    let files = diffs.as_array()?;
    let file = files
        .iter()
        .find(|one| one["new_path"].as_str() == Some(path))?;
    file["diff"].as_str()
}

/// The old file's number for `line` of the new one; none when the diff added it.
pub(crate) fn old_of(diff: &str, line: u32) -> Option<u32> {
    let mut shift: i64 = 0;
    for hunk in diff.split("\n@@").map(|one| one.trim_start_matches("@@")) {
        let Some((old, new)) = starts(hunk) else {
            continue;
        };
        if line < new {
            break;
        }
        let (mut old, mut new) = (old, new);
        for row in hunk.lines().skip(1) {
            match row.chars().next() {
                Some('+') if new == line => return None,
                Some('+') => new += 1,
                Some('-') => old += 1,
                Some('\\') => {}
                _ if new == line => return Some(old),
                _ => (old, new) = (old + 1, new + 1),
            }
        }
        shift = i64::from(new) - i64::from(old);
    }
    u32::try_from(i64::from(line) - shift).ok()
}

/// A hunk's first old and new line, from its head `-a,b +c,d @@`.
fn starts(hunk: &str) -> Option<(u32, u32)> {
    let head = hunk.lines().next()?;
    let mut parts = head.split_whitespace();
    let old = parts
        .next()?
        .strip_prefix('-')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    let new = parts
        .next()?
        .strip_prefix('+')?
        .split(',')
        .next()?
        .parse()
        .ok()?;
    Some((old, new))
}

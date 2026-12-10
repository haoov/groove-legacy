//! A text searched through a worktree's files under its ignore rules, or through some of them.

use std::io::BufRead;
use std::ops::Range;
use std::path::{Component, Path};

use groove_types::Result;

/// A file larger than this is skipped.
const FILE_MAX: u64 = 1024 * 1024;

/// One line that holds the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub path: String,
    /// Counted from 1.
    pub line: u32,
    pub text: String,
    /// Where the text stands in the line, in bytes.
    pub at: Range<usize>,
}

/// Every line under `dir` that holds `needle`, at most `cap`, in `only` when it names files; case
/// is kept only when the needle holds a capital.
pub async fn search(dir: &Path, needle: &str, only: &[String], cap: usize) -> Result<Vec<Found>> {
    let (dir, needle, only) = (dir.to_path_buf(), needle.to_string(), only.to_vec());
    crate::off(move || searched(&dir, &needle, &only, cap)).await
}

pub(crate) fn searched(dir: &Path, needle: &str, only: &[String], cap: usize) -> Vec<Found> {
    let folded = !needle.chars().any(char::is_uppercase);
    let mut out = Vec::new();
    for path in files(dir, only) {
        let file = dir.join(&path);
        if std::fs::metadata(&file).is_ok_and(|meta| meta.len() <= FILE_MAX) {
            lines_of(&file, (&path, needle, folded), &mut out, cap);
        }
        if out.len() >= cap {
            break;
        }
    }
    out
}

/// The files to search: those named under `dir`, else every file the ignore rules leave.
fn files(dir: &Path, only: &[String]) -> Vec<String> {
    let under = |path: &&String| {
        Path::new(path.as_str())
            .components()
            .all(|part| matches!(part, Component::Normal(_) | Component::CurDir))
    };
    match only.is_empty() {
        true => crate::listed(dir, usize::MAX),
        false => only.iter().filter(under).cloned().collect(),
    }
}

/// Each line of the file at `file` that holds the needle, until `cap` are found; a binary file
/// holds none.
fn lines_of(
    file: &Path,
    (path, needle, folded): (&str, &str, bool),
    out: &mut Vec<Found>,
    cap: usize,
) {
    let Ok(read) = std::fs::File::open(file) else {
        return;
    };
    let lowered = needle.to_lowercase();
    for (at, line) in std::io::BufReader::new(read).lines().enumerate() {
        let Ok(line) = line else {
            return;
        };
        let start = match folded {
            true => line.to_lowercase().find(&lowered),
            false => line.find(needle),
        };
        if let Some(start) = start.filter(|one| line.is_char_boundary(*one)) {
            let end = (start + needle.len()).min(line.len());
            let line_no = u32::try_from(at + 1).unwrap_or(u32::MAX);
            out.push(Found {
                path: path.to_string(),
                line: line_no,
                text: line,
                at: start..end,
            });
            if out.len() >= cap {
                return;
            }
        }
    }
}

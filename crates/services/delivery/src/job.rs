//! One job's log, read whole and shown in the editor, read-only.

use groove_text::{Buffer, Document};

#[derive(Debug)]
pub struct JobLog {
    pub id: String,
    pub name: String,
    /// The log once read; none while it is.
    pub buffer: Option<Buffer>,
    pub failed: Option<String>,
}

impl JobLog {
    /// The job asked for, its log not read yet.
    pub fn asked(id: String, name: String) -> Self {
        Self {
            id,
            name,
            buffer: None,
            failed: None,
        }
    }

    /// Its log, cleaned of terminal codes, each GitHub time cut to the clock a pod's log shows.
    pub fn read(&mut self, text: &str) {
        let lines: Vec<String> = text.lines().map(|one| clocked(&plain(one))).collect();
        let doc = Document::new(&format!("{}.log", self.name), &lines.join("\n"));
        self.buffer = Some(Buffer::new(doc));
    }
}

/// The line without its terminal escapes, and without what a carriage return wrote over.
fn plain(line: &str) -> String {
    let line = line.rsplit('\r').next().unwrap_or(line);
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars();
    while let Some(one) = chars.next() {
        if one != '\u{1b}' {
            out.push(one);
            continue;
        }
        if chars.next() == Some('[') {
            for end in chars.by_ref() {
                if end.is_ascii_alphabetic() {
                    break;
                }
            }
        }
    }
    out
}

/// `2026-11-27T11:32:03.7124460Z words` as `11:32:03.712 words`; any other line as it is.
fn clocked(line: &str) -> String {
    let stamped = line.len() > 28 && line.as_bytes()[10] == b'T' && line.as_bytes()[27] == b'Z';
    match stamped {
        true => format!("{} {}", &line[11..23], &line[29.min(line.len())..]),
        false => line.to_string(),
    }
}

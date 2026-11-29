//! One job's log, read whole and shown in the editor, read-only.

use groove_text::{Buffer, Document};

#[derive(Debug)]
pub struct JobLog {
    pub id: String,
    pub name: String,
    /// The lines shown: the whole log, or one section of it; none while it is read.
    pub buffer: Option<Buffer>,
    pub failed: Option<String>,
    /// GitLab's sections or GitHub's step groups, each a name over its lines.
    pub sections: Vec<(String, std::ops::Range<usize>)>,
    /// The section shown; none for the whole log.
    pub shown: Option<usize>,
    lines: Vec<String>,
}

impl JobLog {
    /// The job asked for, its log not read yet.
    pub fn asked(id: String, name: String) -> Self {
        Self {
            id,
            name,
            buffer: None,
            failed: None,
            sections: Vec::new(),
            shown: None,
            lines: Vec::new(),
        }
    }

    /// Its log, cleaned of terminal codes, each GitHub time cut to the clock a pod's log shows,
    /// its sections marked.
    pub fn read(&mut self, text: &str) {
        let (mut lines, mut sections) = (Vec::new(), Vec::new());
        let mut open: Option<(String, usize)> = None;
        for raw in text.lines() {
            let line = clocked(&plain(raw));
            if let Some(name) = opened(raw, &line) {
                closed(&mut sections, open.take(), lines.len());
                open = Some((name, lines.len()));
            }
            if ended(raw, &line) {
                closed(&mut sections, open.take(), lines.len());
                continue;
            }
            lines.push(line);
        }
        closed(&mut sections, open.take(), lines.len());
        (self.lines, self.sections) = (lines, sections);
        self.show(None);
    }

    /// The whole log shown, or one of its sections.
    pub fn show(&mut self, section: Option<usize>) {
        let range = section
            .and_then(|at| self.sections.get(at))
            .map(|(_, one)| one.clone());
        let range = range.unwrap_or(0..self.lines.len());
        let text = self.lines[range].join("\n");
        self.shown = section.filter(|at| *at < self.sections.len());
        let doc = Document::new(&format!("{}.log", self.name), &text);
        self.buffer = Some(Buffer::new(doc));
    }
}

/// The section a line opens: GitLab's `section_start:time:name`, or GitHub's `##[group]name`.
fn opened(raw: &str, line: &str) -> Option<String> {
    if let Some(at) = raw.find("section_start:") {
        let rest = &raw[at + "section_start:".len()..];
        let name = rest.split(':').nth(1)?;
        let name = name.split(['[', '\r']).next()?.replace('_', " ");
        return Some(name.trim().to_string()).filter(|one| !one.is_empty());
    }
    let at = line.find("##[group]")?;
    Some(line[at + "##[group]".len()..].trim().to_string()).filter(|one| !one.is_empty())
}

/// Whether the line only closes a section.
fn ended(raw: &str, line: &str) -> bool {
    raw.contains("section_end:") || line.contains("##[endgroup]")
}

fn closed(
    sections: &mut Vec<(String, std::ops::Range<usize>)>,
    open: Option<(String, usize)>,
    end: usize,
) {
    if let Some((name, from)) = open.filter(|(_, from)| *from < end) {
        sections.push((name, from..end));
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

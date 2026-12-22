//! Text a human confirms, with every character that hides or reorders text made visible.

/// A control, zero-width or bidi character, which reads as nothing or moves what follows.
pub fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{00AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}')
        || matches!(c, '\u{2060}'..='\u{2069}' | '\u{FEFF}')
}

/// `text` with each hidden character but a newline or a tab written as its `\u{…}` code.
pub fn shown(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\n' | '\t' => c.to_string(),
            c if hidden(c) => format!("\\u{{{:04X}}}", c as u32),
            c => c.to_string(),
        })
        .collect()
}

//! What frames a note's words: the header a comment opens on, the field a reply is typed in.

use groove_types::Note;
use groove_ui_kit::base::style::Role;

#[derive(Debug, Clone, Default)]
pub struct Header {
    pub author: String,
    /// Its Conventional Comments label, and the decorations after it.
    pub label: Option<(String, Vec<String>)>,
    /// The lines the note is about, on its opening comment.
    pub lines: String,
    pub at: groove_types::Timestamp,
    pub reply: bool,
    /// A draft of the agent's review, not posted.
    pub draft: bool,
}

/// A row of the field the words are typed in: whether it opens it, closes it, and has the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Field {
    pub first: bool,
    pub last: bool,
    pub lit: bool,
}

/// What a note row carries: whether it opens the note, its words and its state.
#[derive(Debug, Clone, Copy)]
pub struct Noted<'a> {
    pub resolved: bool,
    /// The words as Markdown; the plain text is drawn when there is none.
    pub prose: Option<&'a groove_ui_kit::markdown::Row>,
    pub head: Option<&'a Header>,
    /// A row of the field the words are typed in.
    pub field: Option<Field>,
}

impl Header {
    /// The header of `note`'s comment `at`, standing on `lines`.
    pub fn of(note: &Note, at: usize, lines: String) -> Self {
        let Some(said) = note.said.get(at) else {
            return Self::default();
        };
        let label = groove_types::labelled(&said.body).map(|one| {
            let decorations = one.decorations.iter().map(|one| one.to_string());
            (one.label.to_string(), decorations.collect())
        });
        Self {
            author: said.author.clone(),
            label,
            lines,
            at: said.at,
            reply: at > 0,
            draft: note.drafted().is_some(),
        }
    }
}

/// The colour a Conventional Comments label reads in.
pub fn label_role(label: &str) -> Role {
    match label {
        "issue" => Role::Bad,
        "suggestion" => Role::Working,
        "question" => Role::Attention,
        "todo" => Role::Warn,
        "praise" => Role::Ok,
        _ => Role::Faint,
    }
}

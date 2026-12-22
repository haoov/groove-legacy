//! One typed input: a buffer edited as the code is, typing in INSERT, moving in NORMAL.

use groove_controllers::workspace_service::Buffer;
use groove_types::{Caret, Edit};
use groove_ui_kit::widgets::Typing;

#[derive(Debug, Default, Clone)]
pub struct Input {
    buffer: Buffer,
    text: String,
    normal: bool,
    /// VISUAL by rows or by cells, over NORMAL.
    visual: Option<bool>,
    /// The keys of a NORMAL prefix typed, and the count before them.
    pub(crate) pending: String,
    pub(crate) count: Option<usize>,
    /// It holds several lines, as a note does.
    many: bool,
}

impl PartialEq for Input {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
            && self.normal == other.normal
            && self.visual == other.visual
            && self.many == other.many
            && self.buffer.selections() == other.buffer.selections()
    }
}

impl Eq for Input {}

impl Input {
    /// An input holding `text`, its caret at the end, in INSERT.
    pub fn of(text: &str) -> Self {
        let mut input = Self::default();
        input.set(text);
        input
    }

    /// An input of several lines holding `text`, its caret at the end, in INSERT.
    pub fn lines(text: &str) -> Self {
        let mut input = Self {
            many: true,
            ..Self::default()
        };
        input.set(text);
        input
    }

    pub fn many(&self) -> bool {
        self.many
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    /// The text before the caret, on its line.
    pub fn before(&self) -> String {
        let caret = self.caret();
        let line = self.text.split('\n').nth(caret.line).unwrap_or_default();
        line.chars().take(caret.column).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn caret(&self) -> Caret {
        self.buffer.caret()
    }

    pub fn buffer(&self) -> &Buffer {
        &self.buffer
    }

    /// Emptied, back in INSERT.
    pub fn clear(&mut self) {
        self.set("");
    }

    /// Takes this text whole, its caret at the end, back in INSERT.
    pub fn set(&mut self, text: &str) {
        self.buffer = Buffer::plain(text);
        (self.text, self.normal, self.visual) = (text.to_string(), false, None);
    }

    /// `text` at the caret; every break a space on one line.
    pub fn paste(&mut self, text: &str) {
        let text = match self.many {
            true => text.replace("\r\n", "\n"),
            false => Self::one_line(text),
        };
        self.edit(&Edit::Insert(text));
    }

    /// The text a one-line input can hold: every break a space, and none at its ends.
    pub fn one_line(text: &str) -> String {
        text.replace(['\n', '\r'], " ").trim().to_string()
    }

    /// One edit; true when it changed the text.
    pub fn edit(&mut self, edit: &Edit) -> bool {
        self.buffer.edit(edit);
        let text = self.buffer.text();
        let changed = text != self.text;
        self.text = text;
        changed
    }

    pub fn normal(&self) -> bool {
        self.normal
    }

    pub fn set_normal(&mut self) {
        (self.normal, self.visual) = (true, None);
    }

    pub fn set_insert(&mut self) {
        (self.normal, self.visual) = (false, None);
        (self.pending, self.count) = (String::new(), None);
    }

    pub fn visual(&self) -> Option<bool> {
        self.visual
    }

    pub fn set_visual(&mut self, visual: Option<bool>) {
        (self.normal, self.visual) = (true, visual);
    }

    /// One caret at `caret`, nothing held.
    pub fn follow(&mut self, caret: Caret) {
        self.buffer.follow(caret);
    }

    /// One caret holding `held`.
    pub fn holding(&mut self, held: groove_types::Selection) {
        self.buffer.holding(held);
    }

    /// The keys back in: the caret at the end, in INSERT.
    pub fn entered(&mut self) {
        self.buffer.edit(&Edit::Move(groove_types::Motion::LineEnd));
        self.set_insert();
    }

    /// What a field draws of it.
    pub fn typing(&self) -> Typing<'_> {
        Typing {
            text: &self.text,
            before: self.before(),
            selected: self.selected(),
        }
    }

    /// The characters selected on the caret's line, from the first to past the last.
    pub fn selected(&self) -> Option<(usize, usize)> {
        let line = self.caret().line;
        let chars = self.text.split('\n').nth(line)?.chars().count();
        let selection = self.buffer.selections().first()?;
        selection.on(line, chars).map(|(from, to, _)| (from, to))
    }
}

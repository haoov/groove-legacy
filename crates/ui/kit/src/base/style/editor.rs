//! The grounds under the editor's text: a selection, the word at the caret, a match.

use groove_gfx::{Color, TextStyle};

use super::Styles;

impl Styles {
    /// Code or a log line's words in a syntax colour, in the grid's light face.
    pub fn captured(&self, capture: groove_types::Capture) -> TextStyle {
        let mut style = self.thin(super::Role::Text);
        style.color = self.syntax(capture);
        style
    }

    /// The band under what a caret holds.
    pub fn held(&self) -> Color {
        self.palette
            .base
            .mix(self.palette.surface1, crate::base::tokens::HELD)
    }

    /// Under a selection: VISUAL's purple, apart from the held row's ground.
    pub fn selection(&self) -> Color {
        self.palette
            .base
            .mix(self.palette.mauve, crate::base::tokens::SELECTION)
    }

    /// Under the row the keys hold: the raised ground a chosen tab stands on.
    pub fn here_ground(&self) -> Color {
        self.palette.surface1
    }

    /// A scope's guide down the indent: the comment colour, part way into the ground.
    pub fn guide(&self) -> Color {
        let comment = self.syntax(groove_types::Capture::Comment);
        self.palette.base.mix(comment, crate::base::tokens::GUIDE)
    }

    /// Under the word the caret rests in and its occurrences, dimmer than a selection.
    pub fn occurs(&self) -> Color {
        self.palette
            .base
            .mix(self.palette.surface1, crate::base::tokens::OCCURS)
    }

    /// Under a match a search found, as a selection is.
    pub fn found(&self) -> Color {
        self.palette
            .base
            .mix(self.palette.rosewater, crate::base::tokens::FOUND)
    }
}

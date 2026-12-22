//! What the agent pane remembers between frames: the prompt, the scroll, a drag, what is open.

use groove_types::Stamped;

use crate::views;

/// Which line the band at the command line's foot holds.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Band {
    #[default]
    Agent,
    /// Groove's commands, after `:`.
    Command,
    /// What the finder's sources find, after `?`.
    Find,
}

/// The card of the agent's first ask: the ask it stands for, the option held, its scroll, its rows.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Carded {
    pub id: String,
    pub place: crate::grid::Place,
    pub counted: crate::grid::Counted,
}

/// The agent pane: its conversation, the prompt, and what the pointer does to them.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AgentUi {
    pub prompt: views::session::Prompt,
    /// The pane that had the keys before a line took them.
    pub from: Option<crate::Focus>,
    /// The row the keys hold, and how far the conversation is scrolled up from its end.
    pub place: crate::grid::Place,
    /// What a drag holds of the conversation: where it started and where it is, the scroll taken out.
    pub reading: Option<((f32, f32), (f32, f32))>,
    /// The glances whose commands show whole, by their first command.
    pub opened: Stamped<Vec<String>>,
    pub said: super::grid::Said,
    pub counted: crate::grid::Counted,
    /// The command `/` offers that Enter or Tab takes.
    pub offered: usize,
    /// Escape put the offers away until the prompt changes.
    pub hushed: bool,
    /// The options picked so far for the ask that id names, one per question.
    pub picked: Option<(String, Vec<String>)>,
    pub asked: Carded,
    /// The proposed commands typed into a terminal, by their tool call.
    pub typed: Stamped<Vec<String>>,
    /// The proposed commands the user dropped, by their tool call.
    pub dropped: Stamped<Vec<String>>,
    pub band: Band,
    /// The command line shows its terminal, not a line.
    pub shell: bool,
    pub command: views::session::Prompt,
    pub find: views::session::Prompt,
    /// The source and search the `?` line last asked to be read.
    pub sought: Option<(crate::finder::Source, String)>,
    /// The argument step whose listing the `:` line last asked for.
    pub refreshed: Option<(crate::palette::Action, usize)>,
}

impl AgentUi {
    /// The line the band types into: Groove's or the agent's.
    pub fn line(&self) -> &views::session::Prompt {
        match self.band {
            Band::Agent => &self.prompt,
            Band::Command => &self.command,
            Band::Find => &self.find,
        }
    }

    pub fn line_mut(&mut self) -> &mut views::session::Prompt {
        match self.band {
            Band::Agent => &mut self.prompt,
            Band::Command => &mut self.command,
            Band::Find => &mut self.find,
        }
    }

    /// The options picked for the ask `id`; none for any other.
    pub fn picked(&self, id: &str) -> Vec<String> {
        let held = self.picked.as_ref().filter(|(one, _)| one == id);
        held.map(|(_, picked)| picked.clone()).unwrap_or_default()
    }

    /// The card's place, kept for the ask `id` and started again for any other.
    pub fn card_on(&mut self, id: &str) -> &mut crate::grid::Place {
        if self.asked.id != id {
            self.asked = Carded {
                id: id.to_string(),
                ..Carded::default()
            };
        }
        &mut self.asked.place
    }

    /// A point on the screen as one of the conversation's own, its scroll taken out.
    pub fn unscrolled(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x, y - self.place.scroll)
    }

    /// The ends of what a drag holds of the conversation, on the screen at its scroll.
    pub fn held(&self) -> Option<((f32, f32), (f32, f32))> {
        let ((a, b), (c, d)) = self.reading?;
        Some(((a, b + self.place.scroll), (c, d + self.place.scroll)))
    }
}

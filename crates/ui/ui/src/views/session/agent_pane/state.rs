//! What the agent pane remembers between frames: the prompt, the scroll, a drag, what is open.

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

/// The agent pane: its conversation, the prompt, and what the pointer does to them.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct AgentUi {
    pub prompt: views::session::Prompt,
    /// How far the conversation is scrolled up from its end, in pixels.
    pub scroll: f32,
    /// What a drag holds of the conversation: where it started and where it is, the scroll taken out.
    pub reading: Option<((f32, f32), (f32, f32))>,
    /// The row the keys hold: a block, and on a run of edits one of its files.
    pub held: Option<super::grid::Held>,
    /// The glances whose commands show whole, by their first command.
    pub opened: Vec<String>,
    pub said: super::grid::Said,
    pub counted: crate::views::grid::Counted<super::grid::Key>,
    /// The command `/` offers that Enter or Tab takes.
    pub offered: usize,
    /// Escape put the offers away until the prompt changes.
    pub hushed: bool,
    /// The options picked so far for the ask that id names, one per question.
    pub picked: Option<(String, Vec<String>)>,
    /// How far the command on the ask that id names is scrolled down, in pixels.
    pub asked: (String, f32),
    /// The proposed commands typed into a terminal, by their tool call.
    pub typed: Vec<String>,
    /// The proposed commands the user dropped, by their tool call.
    pub dropped: Vec<String>,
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

    /// How far the command on the ask `id` is scrolled; none for any other ask.
    pub fn asked_scroll(&self, id: &str) -> f32 {
        if self.asked.0 == id {
            self.asked.1
        } else {
            0.0
        }
    }

    /// A point on the screen as one of the conversation's own, its scroll taken out.
    pub fn unscrolled(&self, (x, y): (f32, f32)) -> (f32, f32) {
        (x, y - self.scroll)
    }

    /// The ends of what a drag holds of the conversation, on the screen at its scroll.
    pub fn held(&self) -> Option<((f32, f32), (f32, f32))> {
        let ((a, b), (c, d)) = self.reading?;
        Some(((a, b + self.scroll), (c, d + self.scroll)))
    }
}

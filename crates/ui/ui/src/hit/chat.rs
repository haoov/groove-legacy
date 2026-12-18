//! Where each pane of the grid stood in the last frame, for the keys to walk them.

use groove_gfx::Rect;

#[derive(Debug, Default)]
pub struct Laid {
    /// Where the column's rows show on the screen.
    pub room: Rect,
    /// How many characters a row holds.
    pub cols: usize,
}

impl super::Hits {
    pub fn chat_mut(&mut self) -> &mut Laid {
        &mut self.chat
    }

    pub fn chat(&self) -> &Laid {
        &self.chat
    }

    pub fn forge_mut(&mut self) -> &mut Laid {
        &mut self.forge
    }

    pub fn forge(&self) -> &Laid {
        &self.forge
    }

    pub fn overview_mut(&mut self) -> &mut Laid {
        &mut self.overview
    }

    pub fn overview(&self) -> &Laid {
        &self.overview
    }

    pub fn listed_mut(&mut self) -> &mut Laid {
        &mut self.listed
    }

    pub fn board_mut(&mut self) -> &mut Laid {
        &mut self.board
    }

    pub fn board(&self) -> &Laid {
        &self.board
    }

    pub fn listed(&self) -> &Laid {
        &self.listed
    }

    pub fn object_mut(&mut self) -> &mut Laid {
        &mut self.object
    }

    pub fn object(&self) -> &Laid {
        &self.object
    }

    pub fn settings_mut(&mut self) -> &mut Laid {
        &mut self.settings
    }

    pub fn settings(&self) -> &Laid {
        &self.settings
    }

    pub fn terminal_mut(&mut self) -> &mut Laid {
        &mut self.terminal
    }

    pub fn terminal(&self) -> &Laid {
        &self.terminal
    }

    pub fn popup_mut(&mut self) -> &mut Laid {
        &mut self.popup
    }

    pub fn popup(&self) -> &Laid {
        &self.popup
    }

    pub fn asked_mut(&mut self) -> &mut Laid {
        &mut self.asked
    }

    pub fn asked(&self) -> &Laid {
        &self.asked
    }

    pub fn rail_mut(&mut self) -> &mut Laid {
        &mut self.rail
    }

    pub fn rail(&self) -> &Laid {
        &self.rail
    }

    pub fn fed_mut(&mut self) -> &mut Laid {
        &mut self.fed
    }

    pub fn fed(&self) -> &Laid {
        &self.fed
    }

    pub fn stream_mut(&mut self) -> &mut Laid {
        &mut self.stream
    }

    pub fn stream(&self) -> &Laid {
        &self.stream
    }

    pub fn job_mut(&mut self) -> &mut Laid {
        &mut self.job
    }

    pub fn job(&self) -> &Laid {
        &self.job
    }

    pub fn aside_mut(&mut self) -> &mut Laid {
        &mut self.aside
    }

    pub fn aside(&self) -> &Laid {
        &self.aside
    }
}

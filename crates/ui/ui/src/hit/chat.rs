//! Where the conversation's, the MR's, the Overview's, the Kubernetes list's and the object's grids stood in the last frame, for the keys to walk them.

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

    pub fn listed(&self) -> &Laid {
        &self.listed
    }

    pub fn object_mut(&mut self) -> &mut Laid {
        &mut self.object
    }

    pub fn object(&self) -> &Laid {
        &self.object
    }
}

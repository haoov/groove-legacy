//! Where each scroller keeps its offset.

use crate::Ui;
use crate::hit::{Hits, Scroller};

impl Ui {
    pub(crate) fn offset(&self, which: Scroller) -> f32 {
        match which {
            Scroller::Rail => self.rail.sessions.scroll,
            Scroller::Feed => self.rail.fed.scroll,
            Scroller::Files => self.session.aside.files.scroll,
            Scroller::Code(surface) => self.session.scroll_of(surface),
            Scroller::Across(surface) => self.session.across_of(surface),
            Scroller::Overview => self.session.overview_ui.place.scroll,
            Scroller::Mr => self.session.forge.place.scroll,
            Scroller::Aside => self.session.aside.rest.scroll,
            Scroller::Graphs => self.session.graphs_scroll,
            Scroller::Settings => self.settings.place.scroll,
            Scroller::Resources => self.session.resources.scroll(),
            Scroller::Kinds => self.session.resources.kinds.scroll,
            Scroller::Chat => self.agent.place.scroll,
            Scroller::Prompt => self.agent.line().scroll,
            Scroller::Board => self.board.place.scroll,
            Scroller::Asked => self.agent.asked.place.scroll,
            Scroller::Terminal => self.session.grids.place.scroll,
            Scroller::Popup => self.popup.place.scroll,
        }
    }

    pub(crate) fn set_offset(&mut self, which: Scroller, to: f32) {
        match which {
            Scroller::Rail => self.rail.sessions.scroll = to,
            Scroller::Feed => self.rail.fed.scroll = to,
            Scroller::Files => self.session.aside.files.scroll = to,
            Scroller::Code(surface) => *self.session.scroll_of_mut(surface) = to,
            Scroller::Across(surface) => *self.session.across_of_mut(surface) = to,
            Scroller::Overview => self.session.overview_ui.place.scroll = to,
            Scroller::Mr => self.session.forge.place.scroll = to,
            Scroller::Aside => self.session.aside.rest.scroll = to,
            Scroller::Graphs => self.session.graphs_scroll = to,
            Scroller::Settings => self.settings.place.scroll = to,
            Scroller::Resources => *self.session.resources.scroll_mut() = to,
            Scroller::Kinds => self.session.resources.kinds.scroll = to,
            Scroller::Chat => self.agent.place.scroll = to,
            Scroller::Prompt => self.agent.line_mut().scrolled(to),
            Scroller::Board => self.board.place.scroll = to,
            Scroller::Asked => self.agent.asked.place.scroll = to,
            Scroller::Terminal => self.session.grids.place.scroll = to,
            Scroller::Popup => self.popup.place.scroll = to,
        }
    }

    /// A scrollbar's thumb centred on `y` along its track, the list following it.
    pub(crate) fn thumbed(&mut self, which: Scroller, y: f32, hits: &Hits, least: f32) {
        let Some(track) = hits.rect_of(&crate::hit::Target::Thumb(which)) else {
            return;
        };
        let extent = hits.extent(which);
        let tall = groove_ui_kit::widgets::thumb_height(track.h, extent, least);
        let room = (track.h - tall).max(1.0);
        let share = ((y - track.y - tall / 2.0) / room).clamp(0.0, 1.0);
        self.set_offset(which, share * extent);
    }

    /// The wheel moves one scroller, inside what it could scroll when last drawn.
    pub(crate) fn wheeled(&mut self, which: Scroller, pixels: f32, hits: &Hits) {
        let to = (self.offset(which) - pixels).clamp(0.0, hits.extent(which));
        self.set_offset(which, to);
    }
}

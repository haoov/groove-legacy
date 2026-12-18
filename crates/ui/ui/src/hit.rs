//! What the pointer can reach: the last rect registered over a point wins.

pub mod chat;
mod note;
mod pointing;
pub mod read;
mod target;
mod wake;

pub use note::{Composing, NoteButton};
pub use pointing::{Answering, Picks};
pub use target::Target;

use crate::views::session::Surface;
use groove_gfx::Rect;

/// What the pointer looks like over a region.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    #[default]
    Default,
    /// Over something a click acts on.
    Pointer,
    /// Over a boundary a drag moves sideways.
    ColResize,
    /// Over one a drag moves up and down.
    RowResize,
    /// Over code.
    Text,
    /// Over what a drag moves.
    Grab,
    /// While a drag moves it.
    Grabbing,
    /// Over a corner a drag resizes.
    Resize,
}

/// How the code surface laid its characters out, as the last frame drew it.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Chars {
    /// Where a line's text starts, past the gutters.
    pub left: f32,
    /// How wide one character of it is.
    pub advance: f32,
    /// How far down it was drawn.
    pub scroll: f32,
}

/// A column that scrolls on its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scroller {
    Rail,
    Files,
    /// A code surface's rows, down.
    Code(Surface),
    /// A code surface's text, sideways.
    Across(Surface),
    Overview,
    /// The MR tab's cards.
    Mr,
    /// The rail's own log.
    Feed,
    Settings,
    /// The Kubernetes list, or the object described.
    Resources,
    /// The Kubernetes sidebar.
    Kinds,
    /// The agent's conversation, from its end.
    Chat,
    /// Groove's own prompt, from its first row.
    Prompt,
    /// The board's list.
    Board,
    /// The sidebar, on a mode whose body is not a list.
    Aside,
    /// The Graphs mode's cards.
    Graphs,
    /// The command the agent asks leave to run, on its card.
    Asked,
    /// The drawer's terminal, from its end.
    Terminal,
    Popup,
}

impl Scroller {
    /// Its place among the extents one frame records.
    fn at(self) -> usize {
        match self {
            Scroller::Rail => 0,
            Scroller::Files => 1,
            Scroller::Overview => 2,
            Scroller::Feed => 3,
            Scroller::Settings => 4,
            Scroller::Resources => 5,
            Scroller::Code(surface) => SCROLLERS + surface.at(),
            Scroller::Across(surface) => SCROLLERS + Surface::ALL.len() + surface.at(),
            Scroller::Kinds => 6,
            Scroller::Mr => 7,
            Scroller::Chat => 8,
            Scroller::Prompt => 9,
            Scroller::Aside => 10,
            Scroller::Board => 11,
            Scroller::Graphs => 12,
            Scroller::Asked => 13,
            Scroller::Terminal => 14,
            Scroller::Popup => 15,
        }
    }
}

/// How many scrollers there are, a code surface's two aside.
const SCROLLERS: usize = 16;
/// Every scroller, each code surface's two included.
const EXTENTS: usize = SCROLLERS + 2 * Surface::ALL.len();

/// What one code surface laid out this frame.
#[derive(Debug, Default, Clone)]
struct Coded {
    rect: Option<Rect>,
    shown: std::ops::Range<usize>,
    wrap: usize,
    chars: Chars,
    caret: Option<(f32, f32)>,
}

/// The row a grid's prompt starts on and how far the rows above it are raised.
pub type Lifted = Option<(usize, f32)>;

/// Where everything was drawn this frame.
#[derive(Debug, Default)]
pub struct Hits {
    regions: Vec<(Rect, Target)>,
    /// How far each column can scroll, one per `Scroller`.
    extents: [f32; EXTENTS],
    /// Each code surface drawn, by `Surface::at`.
    coded: [Coded; 5],
    /// The code surface laid out last.
    laid: Option<Surface>,
    read: Vec<read::Line>,
    typed: read::Typed,
    /// Each subagent's card, by the conversation's scroll that shows it whole.
    sent: Vec<(String, f32)>,
    chat: chat::Laid,
    forge: chat::Laid,
    overview: chat::Laid,
    listed: chat::Laid,
    board: chat::Laid,
    settings: chat::Laid,
    object: chat::Laid,
    terminal: chat::Laid,
    popup: chat::Laid,
    rail: chat::Laid,
    fed: chat::Laid,
    stream: chat::Laid,
    job: chat::Laid,
    /// Where each terminal's grid starts, by its id, and the rows above its prompt lifted by so much.
    grids: Vec<(u64, (f32, f32), Lifted)>,
    /// When an age drawn next reads differently.
    wake: Option<groove_types::Timestamp>,
}

impl Hits {
    #[cfg(test)]
    pub fn regions(&self) -> &[(Rect, Target)] {
        &self.regions
    }

    /// The terminal `id`'s grid drawn from `origin`, its rows above `lifted`'s row raised by its height.
    pub fn grid_at(&mut self, id: u64, origin: (f32, f32), lifted: Lifted) {
        self.grids.push((id, origin, lifted));
    }

    /// Where the terminal `id`'s grid was drawn from, and its lifted rows.
    pub fn grid(&self, id: u64) -> Option<((f32, f32), Lifted)> {
        self.grids
            .iter()
            .find(|(one, ..)| *one == id)
            .map(|(_, at, lifted)| (*at, *lifted))
    }

    pub fn push(&mut self, rect: Rect, target: Target) {
        self.regions.push((rect, target));
    }

    /// How far a column could scroll when it was drawn.
    pub fn scrolls(&mut self, which: Scroller, extent: f32) {
        let at = which.at();
        self.extents[at] = self.extents[at].max(extent);
    }

    pub fn extent(&self, which: Scroller) -> f32 {
        self.extents[which.at()]
    }

    /// Where `surface` was drawn, which a click lands on.
    pub fn code_at(&mut self, surface: Surface, rect: Rect) {
        self.coded[surface.at()].rect = Some(rect);
    }

    pub fn code_rect(&self, surface: Surface) -> Option<Rect> {
        self.coded[surface.at()].rect
    }

    /// Which rows `surface` drew.
    pub fn showing(&mut self, surface: Surface, rows: std::ops::Range<usize>) {
        self.coded[surface.at()].shown = rows;
    }

    pub fn shown(&self, surface: Surface) -> std::ops::Range<usize> {
        self.coded[surface.at()].shown.clone()
    }

    /// How many characters a note row of `surface` holds, as this frame measured it.
    pub fn wraps(&mut self, surface: Surface, cols: usize) {
        self.coded[surface.at()].wrap = cols;
    }

    pub fn wrap(&self, surface: Surface) -> usize {
        self.coded[surface.at()].wrap
    }

    /// Where `surface`'s characters went, for the click that follows.
    pub fn characters(&mut self, surface: Surface, chars: Chars) {
        self.coded[surface.at()].chars = chars;
        self.laid = Some(surface);
    }

    pub fn laid(&self) -> Surface {
        self.laid.unwrap_or(Surface::Diff)
    }

    pub fn chars(&self, surface: Surface) -> Chars {
        self.coded[surface.at()].chars
    }

    pub fn caret_at(&mut self, surface: Surface, at: (f32, f32)) {
        self.coded[surface.at()].caret = Some(at);
    }

    pub fn caret(&self, surface: Surface) -> Option<(f32, f32)> {
        self.coded[surface.at()].caret
    }

    /// The conversation's text, in reading order.
    pub fn reading(&mut self, lines: Vec<read::Line>) {
        self.read = read::ordered(lines);
    }

    pub fn read(&self) -> &[read::Line] {
        &self.read
    }

    pub fn sent_at(&mut self, id: &str, scroll: f32) {
        self.sent.push((id.to_string(), scroll));
    }

    /// The scroll that shows the subagent `id`'s card, as the last frame laid it.
    pub fn sent(&self, id: &str) -> Option<f32> {
        self.sent
            .iter()
            .find(|(one, _)| one == id)
            .map(|(_, at)| *at)
    }

    pub fn typing(&mut self, typed: read::Typed) {
        self.typed = typed;
    }

    pub fn typed(&self) -> &read::Typed {
        &self.typed
    }

    /// The last thing drawn over this point.
    pub fn at(&self, x: f32, y: f32) -> Option<Target> {
        self.topmost(x, y).cloned()
    }

    /// The pointer over this point.
    pub fn cursor_at(&self, x: f32, y: f32) -> Cursor {
        self.topmost(x, y).map(Target::cursor).unwrap_or_default()
    }

    fn topmost(&self, x: f32, y: f32) -> Option<&Target> {
        self.regions
            .iter()
            .rev()
            .find(|(rect, _)| rect.contains(x, y))
            .map(|(_, target)| target)
    }

    /// Where this target was drawn.
    pub fn rect_of(&self, target: &Target) -> Option<Rect> {
        self.regions
            .iter()
            .find(|(_, at)| at == target)
            .map(|(rect, _)| *rect)
    }
}

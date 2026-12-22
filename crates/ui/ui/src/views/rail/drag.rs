//! A session carried across the rail: where it would land, and how the carry is drawn.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::{Section, SessionId};
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::shape::band;
use groove_ui_kit::widgets::{Depth, Pane};

use super::grid::{SessionsPane, key};
use super::item;
use super::order::{Entry, entries};
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::{Blocks, Grid, Pane as _, Sight, paint, scrolled};
use crate::hit::{Hits, Target};
use crate::{Held, Ui};

/// Where a carried session would land: the gap before the `index`th row of `section`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slot {
    pub section: Section,
    pub index: usize,
}

/// The session the rail carries, and where its lifted row's top stands.
pub(crate) fn carried(ui: &Ui) -> Option<(&SessionId, f32)> {
    match &ui.held {
        Some(Held::Session { id, at, grip, .. }) => Some((id, at - grip)),
        _ => None,
    }
}

/// Where `id`'s rows stand now, their top in the window.
pub(crate) fn top_of(
    app: &AppState,
    ui: &Ui,
    (hits, metrics): (&Hits, Metrics),
    id: &SessionId,
) -> Option<f32> {
    let laid = hits.rail();
    let grid = SessionsPane::grid(app, ui, laid.cols)?;
    let sight = Sight {
        rows: grid.len(),
        line: metrics.cell.height,
        room: laid.room.h,
        foot: false,
        pinned: 0,
    };
    let scroll = scrolled::<SessionsPane>(sight, ui.rail.sessions.scroll);
    let row = grid.find((key(id), 0, 0))?;
    Some(laid.room.y + sight.y(row, scroll))
}

/// How many rows a line of the rail takes.
fn rows_of(entry: &Entry) -> usize {
    match entry {
        Entry::Heading(..) => 1,
        Entry::Session(_) => item::ROWS,
    }
}

/// Every gap a drop can take, with how many rows down the list it stands.
fn gaps(app: &AppState, ui: &Ui) -> Vec<(usize, Slot)> {
    let (mut row, mut out, mut count) = (0, Vec::new(), 0);
    let mut section = Section::Active;
    for entry in entries(app, true, &ui.rail) {
        row += rows_of(&entry);
        match entry {
            Entry::Heading(one, _) => (section, count) = (one, 0),
            Entry::Session(_) => count += 1,
        }
        let index = count;
        out.push((row, Slot { section, index }));
    }
    out
}

/// The gap nearest to `y` in the rail's last frame.
pub(crate) fn slot_at(
    app: &AppState,
    ui: &Ui,
    (hits, metrics): (&Hits, Metrics),
    y: f32,
) -> Option<Slot> {
    let (room, line) = (hits.rail().room, metrics.cell.height);
    let lines = entries(app, true, &ui.rail);
    let total: usize = lines.iter().map(rows_of).sum();
    let scroll = ui
        .rail
        .sessions
        .scroll
        .min((total as f32 * line - room.h).max(0.0));
    let at = y - room.y + scroll;
    let near = |one: &&(usize, Slot)| (one.0 as f32 * line - at).abs();
    let gaps = gaps(app, ui);
    let nearest = gaps.iter().min_by(|a, b| near(a).total_cmp(&near(b)));
    nearest.map(|one| one.1)
}

/// What the drop asks: the session, its section, its index once taken out of its own place.
/// Nothing while it would not move.
pub(crate) fn landing(app: &AppState, ui: &Ui) -> Option<(SessionId, Section, usize)> {
    let (id, _) = carried(ui)?;
    let slot = ui.rail.drop?;
    let open = app.session.get(id)?;
    let tops = app.session.in_section(open.state.section);
    let own = tops.iter().position(|one| &one.session.id == id);
    let mut index = slot.index;
    if open.state.section == slot.section
        && let Some(own) = own
    {
        if own < index {
            index -= 1;
        }
        if own == index {
            return None;
        }
    }
    Some((id.clone(), slot.section, index))
}

/// The section a carried row goes to lit, a rule where it would land, the carried one faded.
pub(crate) fn marks(app: &AppState, ui: &Ui) -> Marks {
    let (Some((id, _)), Some(slot)) = (carried(ui), ui.rail.drop) else {
        return Marks::default();
    };
    let tops = app.session.in_section(slot.section);
    let session =
        |open: &groove_controllers::session_service::Open| Target::Session(open.session.id.clone());
    let drop = match (tops.get(slot.index), tops.last()) {
        (Some(one), _) => (session(one), false),
        (None, Some(last)) => (session(last), true),
        (None, None) => (Target::SectionFold(slot.section), true),
    };
    Marks {
        drop: landing(app, ui).map(|_| drop),
        lit: Some(Target::SectionFold(slot.section)),
        ghost: Some(Target::Session(id.clone())),
        ..Marks::default()
    }
}

/// The carried session's rows lifted on glass under the pointer.
pub(crate) fn lifted<B: Blocks<Target = crate::hit::Target>>(
    ctx: &mut Ctx,
    ui: &Ui,
    (grid, rows): (&Grid<B>, Rect),
) {
    let (Some((id, at)), Some(_)) = (carried(ui), ui.rail.drop) else {
        return;
    };
    let Some(first) = grid.find((key(id), 0, 0)) else {
        return;
    };
    let (chain, line) = (grid.chain(first), ctx.cell.height);
    let tall = line * chain as f32;
    let top = (at - rows.y).clamp(0.0, (rows.h - tall).max(0.0));
    let lifted = band(rows, top, tall);
    ctx.layer();
    Pane::new().depth(Depth::Floating).draw(ctx, lifted);
    for (n, (_, one)) in grid.rows(first..first + chain).into_iter().enumerate() {
        paint(ctx, band(lifted, n as f32 * line, line), one);
    }
}

//! The rail's sessions as a pane of the grid: a heading a section, its sessions under it.

use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command, session};
use groove_gfx::Rect;
use groove_types::{Section, SessionId};
use groove_ui_kit::base::style::Role;

use super::order::{Entry, entries, shown};
use super::{drag, item};
use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::overlay::Marks;
use crate::grid::{Blocks, Fold, Grid, Look, Pane, Place, Row, RowKey, Span, key_of};
use crate::hit::{Hits, Scroller, Target, chat::Laid};

pub(crate) struct SessionsPane;

/// The rail's lines, and what lays their rows out.
pub(crate) struct Listed<'a> {
    app: &'a AppState,
    entries: Vec<Entry<'a>>,
    ui: &'a Ui,
    cols: usize,
    revision: u64,
}

impl Blocks for Listed<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.entries.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        match &self.entries[at] {
            Entry::Heading(section, count) => {
                let open = !self.ui.rail.shut.holds(*section);
                vec![headed(*section, *count, open).head(self.cols)]
            }
            Entry::Session(open) => item::rows(self.app, open, self.cols),
        }
    }

    fn size(&self, at: usize) -> Option<usize> {
        Some(match self.entries[at] {
            Entry::Heading(..) => 1,
            Entry::Session(_) => item::ROWS,
        })
    }

    fn key(&self, at: usize) -> u64 {
        match &self.entries[at] {
            Entry::Heading(section, _) => heading(*section),
            Entry::Session(open) => key(&open.session.id),
        }
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// `▾ ACTIVE · 3 ────`, folding the section.
fn headed(section: Section, count: usize, open: bool) -> Fold<'static> {
    let said = format!("{} \u{b7} {count}", label_of(section));
    let target = (Target::SectionFold(section), open);
    Fold::new(
        Look::Rule(Role::Ghost),
        vec![Span::named(said, Role::Faint)],
        target,
    )
}

fn label_of(section: Section) -> &'static str {
    match section {
        Section::Active => "ACTIVE",
        Section::Paused => "PAUSED",
    }
}

/// The key of a section's heading.
pub(crate) fn heading(section: Section) -> u64 {
    key_of(("section", label_of(section)))
}

/// The key of a session's rows.
pub(crate) fn key(id: &SessionId) -> u64 {
    key_of(id)
}

fn is_heading(block: u64) -> bool {
    Section::ALL.into_iter().any(|one| heading(one) == block)
}

/// The stamps of what the rows read.
fn revision(app: &AppState, ui: &Ui, dragging: bool) -> u64 {
    let opens: Vec<u64> = app.session.open.iter().map(|one| one.stamp()).collect();
    let read = (
        app.task.tasks.stamp(),
        app.agent.stamp(),
        app.delivery.held_stamp(),
        app.delivery.reviews.stamp(),
    );
    key_of((opens, read, ui.rail.shut, dragging))
}

impl Pane for SessionsPane {
    type Blocks<'a> = Listed<'a>;
    const SCROLLER: Scroller = Scroller::Rail;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Listed<'a>>> {
        let dragging = ui.rail.drop.is_some();
        let listed = Listed {
            app,
            entries: entries(app, dragging, &ui.rail),
            ui,
            cols,
            revision: revision(app, ui, dragging),
        };
        Some(Grid::kept(listed, &ui.rail.counted[0], cols))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.rail.sessions
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.rail.sessions
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.rail()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.rail_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }

    fn marks(app: &AppState, ui: &Ui) -> Marks {
        drag::marks(app, ui)
    }

    fn held(app: &AppState, ui: &Ui) -> Option<RowKey> {
        match ui.rail.sessions.held {
            Some(held) if is_heading(held.0) => Some(held),
            _ => app.session.selected.as_ref().map(|id| (key(id), 0, 0)),
        }
    }

    fn hold(ui: &mut Ui, app: &AppState, held: Option<RowKey>) -> Vec<Command> {
        ui.rail.sessions.held = held.filter(|one| is_heading(one.0));
        let at = |open: &&Open| held.is_some_and(|one| key(&open.session.id) == one.0);
        let Some(open) = shown(app, &ui.rail).into_iter().find(at) else {
            return Vec::new();
        };
        let session = open.session.id.clone();
        vec![Command::Session(session::Command::Select { session })]
    }
}

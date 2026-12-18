//! What Groove did and heard for the opened sessions, as a log on the grid: newest first, quiet.

use std::collections::HashSet;

use groove_controllers::{AppState, Pending};
use groove_gfx::Rect;
use groove_types::TimelineKind;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::band;

mod line;
mod runs;
pub(crate) mod tip;

use runs::{Item, Run};

use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::{
    Blocks, Field, Fold, Grid, Itemed, Look, Pane, Place, Row, Sight, key_of, scrolled, whole,
};
use crate::hit::{Hits, Scroller, Target, chat::Laid};

pub(crate) struct FeedPane;

/// One block of the feed: a job running now, or a run of what happened, open or shut.
enum Block<'a> {
    Job(&'a Pending),
    Run(Run<'a>, bool),
}

/// The feed's blocks, each under a key of its own.
pub(crate) struct Fed<'a> {
    app: &'a AppState,
    blocks: Vec<(u64, Block<'a>)>,
    cols: usize,
    revision: u64,
}

impl Blocks for Fed<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.blocks.len().max(1)
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        match self.blocks.get(at) {
            None => vec![Field::state("nothing yet", Role::Ghost).row()],
            Some((_, Block::Job(job))) => vec![line::job(&job.label)],
            Some((_, Block::Run(run, open))) => self
                .run(run, *open)
                .into_iter()
                .flat_map(|one| one.1)
                .collect(),
        }
    }

    fn itemed(&self, at: usize) -> Itemed<'_> {
        match self.blocks.get(at) {
            Some((_, Block::Run(run, open))) => self.run(run, *open),
            _ => whole(self.lines(at)),
        }
    }

    fn key(&self, at: usize) -> u64 {
        self.blocks.get(at).map_or(0, |one| one.0)
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

impl<'a> Fed<'a> {
    /// One event as its own row, or several under the row that folds them, one item each.
    fn run(&self, run: &Run<'a>, open: bool) -> Itemed<'a> {
        let newest = run.items[0];
        if run.items.len() == 1 {
            return whole(vec![line::item(self.app, newest)]);
        }
        let head = line::head(self.app, run, open);
        let fold = Fold::new(
            Look::Laid(Box::new(head)),
            Vec::new(),
            (Target::FeedRun(run.key()), open),
        );
        let last = run.items.len() - 1;
        fold.items((self.cols, key_of("head")), || {
            let mut ids = HashSet::new();
            let under = run.items.iter().enumerate();
            under
                .map(|(at, one)| {
                    let mut id = key_of((one.session(), one.at().seconds()));
                    while !ids.insert(id) {
                        id = key_of(id);
                    }
                    (id, vec![line::under(self.app, *one, at == last)])
                })
                .collect()
        })
    }
}

/// The running jobs first, then what happened, newest first, each run under a key of its own.
fn blocks<'a>(app: &'a AppState, ui: &Ui) -> Vec<(u64, Block<'a>)> {
    let mut out: Vec<(u64, Block<'a>)> = app
        .pending
        .iter()
        .rev()
        .map(|job| (key_of(("job", job.id)), Block::Job(job)))
        .collect();
    let mut over = happened(app);
    over.sort_by_key(|one| std::cmp::Reverse(one.at().seconds()));
    let mut keys: HashSet<u64> = out.iter().map(|one| one.0).collect();
    for run in runs::folded(over) {
        let mut key = key_of(("run", run.key()));
        while !keys.insert(key) {
            key = key_of(key);
        }
        let open = ui.rail.open == Some(run.key());
        out.push((key, Block::Run(run, open)));
    }
    out
}

/// What is over: every session's events but the agent's turns, and Groove's own errors and notes.
fn happened(app: &AppState) -> Vec<Item<'_>> {
    let mut out: Vec<Item<'_>> = app
        .session
        .feed
        .iter()
        .filter(|one| !matches!(one.kind, TimelineKind::TurnStart | TimelineKind::TurnEnd))
        .map(Item::Event)
        .collect();
    out.extend(app.errors.iter().map(Item::Bad));
    out.extend(app.notes.iter().map(Item::Said));
    out
}

/// The stamps of what the rows read.
fn revision(app: &AppState, ui: &Ui) -> u64 {
    let opens: Vec<u64> = app.session.open.iter().map(|one| one.stamp()).collect();
    let fed = (
        app.session.feed.stamp(),
        app.errors.stamp(),
        app.notes.stamp(),
        app.pending.stamp(),
    );
    key_of((fed, opens, app.task.tasks.stamp(), ui.rail.open))
}

impl Pane for FeedPane {
    type Blocks<'a> = Fed<'a>;
    const SCROLLER: Scroller = Scroller::Feed;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Fed<'a>>> {
        let fed = Fed {
            app,
            blocks: blocks(app, ui),
            cols,
            revision: revision(app, ui),
        };
        Some(Grid::kept(fed, &ui.rail.counted[1], cols))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.rail.fed
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.rail.fed
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.fed()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.fed_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }
}

/// The entry of the line under the pointer, kept to float beside the rail.
pub(crate) fn tipped(
    ctx: &mut Ctx,
    (app, ui): (&AppState, &Ui),
    (grid, sight, room): (&Grid<Fed>, Sight, Rect),
) {
    let scroll = scrolled::<FeedPane>(sight, ui.rail.fed.scroll);
    for (at, row) in grid.rows(sight.seen(scroll)) {
        let (Some(target), Some((_, block))) = (&row.target, grid.line(at)) else {
            continue;
        };
        let Some((_, Block::Run(run, _))) = grid.blocks.blocks.get(block) else {
            continue;
        };
        let item = match target {
            Target::FeedLine(session, when) => run
                .items
                .iter()
                .find(|one| one.session() == session.as_ref() && one.at() == *when),
            _ => run.items.first(),
        };
        if let Some(item) = item {
            let line = band(room, sight.y(at, scroll), sight.line);
            tip::offer(ctx, line, target, (app, *item));
        }
    }
}

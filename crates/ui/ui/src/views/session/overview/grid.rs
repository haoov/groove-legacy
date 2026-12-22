//! The Overview on a grid: the head, the task, the plan, then each repo with its worktrees.

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::{Repo, Task, Worktree};
use groove_ui_kit::base::style::Role;

use crate::Ui;
use crate::grid::{self as shared, Blocks, Fold, Itemed, Row, Said, Span, key_of, prose};
use crate::views::session::agent_pane::grid::wrap;
use crate::views::session::cards;
use crate::views::session::plan::Planning;

mod head;
mod plan;
mod repo;

/// The cells a section's rows stand in from its rule.
pub(crate) const INSET: usize = 2;
/// The cells a worktree's row stands in.
pub(crate) const TREE: usize = 4;

pub(crate) const TASK: &str = "task";
pub(crate) const PLAN: &str = "plan";
pub(crate) const REPOS: &str = "repos";
const HEAD: &str = "head";

/// What lays out its own rows.
pub(crate) enum Block<'a> {
    Head(Option<&'a str>),
    Task(&'a Task, Option<&'a str>, bool),
    Plan(bool),
    Repos(usize, bool),
    Repo(&'a Repo, Vec<&'a Worktree>, bool),
}

/// The Overview's blocks, and what lays their rows out.
pub(crate) struct Overview<'a> {
    pub blocks: Vec<Block<'a>>,
    pub seen: Seen<'a>,
    revision: u64,
}

pub(crate) type Grid<'a> = shared::Grid<Overview<'a>>;

/// What the rows need beyond the blocks.
pub(crate) struct Seen<'a> {
    pub app: &'a AppState,
    pub open: &'a Open,
    pub planning: Option<&'a Planning>,
    pub said: &'a Said,
    pub cols: usize,
}

/// The selected session's Overview at `cols` characters.
pub(crate) fn of<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<'a>> {
    let open = app.session.selected()?;
    let seen = Seen {
        app,
        open,
        planning: ui.session.planning.as_ref(),
        said: &ui.session.overview_ui.said,
        cols: cols.max(TREE + 1),
    };
    let overview = Overview {
        blocks: blocks(app, ui, open),
        seen,
        revision: revision(app, ui),
    };
    let counted = &ui.session.overview_ui.counted;
    Some(shared::Grid::kept(overview, counted, cols).pinning(1))
}

/// The stamps of what the rows read.
fn revision(app: &AppState, ui: &Ui) -> u64 {
    let task = (app.task.tasks.stamp(), app.task.bodies.stamp());
    let delivery = (app.delivery.held_stamp(), app.delivery.reviews.stamp());
    let seen = (ui.session.cards.stamp(), ui.session.planning.stamp());
    key_of((app.session.selected_stamp(), task, delivery, seen))
}

/// The head, the task, the plan, then the repos.
fn blocks<'a>(app: &'a AppState, ui: &Ui, open: &'a Open) -> Vec<Block<'a>> {
    let shown = |key: &str| cards::shown(ui, key);
    let worked = app.task.worked(&open.session);
    let mut out = vec![Block::Head(worked.and_then(|one| one.url.as_deref()))];
    if let Some(one) = worked {
        let body = app.task.body(&one.short_id);
        let body = body.filter(|one| !one.trim().is_empty());
        out.push(Block::Task(one, body, shown(TASK)));
    }
    out.push(Block::Plan(shown(PLAN)));
    let repos = shown(REPOS);
    out.push(Block::Repos(open.repos.len(), repos));
    if repos {
        for one in &open.repos {
            let held = open.worktrees.iter().filter(|w| w.repo == one.id);
            out.push(Block::Repo(one, held.collect(), shown(one.id.as_str())));
        }
    }
    out
}

impl<'a> Blocks for Overview<'a> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.blocks.len()
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn key(&self, at: usize) -> u64 {
        key_of(match &self.blocks[at] {
            Block::Head(_) => HEAD,
            Block::Task(..) => TASK,
            Block::Plan(_) => PLAN,
            Block::Repos(..) => REPOS,
            Block::Repo(repo, ..) => repo.id.as_str(),
        })
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        let items = self.itemed(at).into_iter();
        items.flat_map(|(_, rows)| rows).collect()
    }

    fn itemed(&self, at: usize) -> Itemed<'_> {
        let mut out = Out::new(&self.seen);
        match &self.blocks[at] {
            Block::Head(page) => head::rows(&mut out, *page),
            Block::Task(task, body, open) => out.task(task, *body, *open),
            Block::Plan(open) => plan::rows(&mut out, *open),
            Block::Repos(count, open) => {
                let fold = Fold::card(format!("REPOS · {count}"), Role::Faint, (REPOS, *open));
                out.push(fold.head(out.seen.cols));
            }
            Block::Repo(repo, held, open) => repo::rows(&mut out, repo, held, *open),
        }
        out.itemed()
    }
}

pub(super) type Out<'a, 's> = shared::Out<'a, 's, Seen<'a>>;

impl<'a> Out<'a, '_> {
    /// `text` as Markdown rows past the inset.
    pub(super) fn prose(&mut self, text: &str, role: Role) {
        let seen = (self.seen.said, self.seen.cols);
        for row in prose::rows(seen, text, (role, INSET), &Row::blank()) {
            self.push(row);
        }
    }

    fn task(&mut self, task: &'a Task, body: Option<&str>, open: bool) {
        let fold = Fold::card(
            format!("TASK · {}", task.short_id),
            Role::Faint,
            (TASK, open),
        );
        self.folded(fold, self.seen.cols, |out| {
            out.item("title");
            for piece in wrap(&task.title, out.seen.cols - INSET) {
                let mut row = Row::blank();
                row.to(INSET).push(Span::named(piece, Role::Text));
                out.push(row);
            }
            if let Some(text) = body {
                out.item("body");
                out.push(Row::blank());
                out.prose(text, Role::Muted);
            }
        });
        self.item("end");
        self.push(Row::blank());
    }
}

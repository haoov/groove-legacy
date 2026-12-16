//! The Overview on a grid: the head, the task, the plan, then each repo with its worktrees.

use std::hash::{DefaultHasher, Hash, Hasher};

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::{Repo, Task, Timestamp, Worktree};
use groove_ui_kit::base::style::Role;

use crate::Ui;
use crate::hit::Target;
use crate::views::grid::rule::{Named, ruled};
use crate::views::grid::{self as shared, Blocks, Fold, Row, RowKey, Said, Span, key_of, prose};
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
}

pub(crate) type Grid<'a> = shared::Grid<Overview<'a>>;

/// What the rows need beyond the blocks.
pub(crate) struct Seen<'a> {
    pub app: &'a AppState,
    pub open: &'a Open,
    pub planning: Option<&'a Planning>,
    /// Where a carried step would land.
    pub drop: Option<usize>,
    pub said: &'a Said,
    pub cols: usize,
    pub now: Timestamp,
}

/// The width, then what the rows are laid out from, hashed.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    cols: usize,
    laid: u64,
}

/// The selected session's Overview at `cols` characters.
pub(crate) fn of<'a>(
    app: &'a AppState,
    ui: &'a Ui,
    (cols, now): (usize, Timestamp),
) -> Option<Grid<'a>> {
    let open = app.session.selected()?;
    let carried = matches!(ui.held, Some(crate::Held::Step { .. }));
    let seen = Seen {
        app,
        open,
        planning: ui.session.planning.as_ref(),
        drop: ui.session.step_drop.filter(|_| carried),
        said: &ui.session.overview_ui.said,
        cols: cols.max(TREE + 1),
        now,
    };
    let overview = Overview {
        blocks: blocks(app, ui, open),
        seen,
    };
    let key = Key {
        cols: overview.seen.cols,
        laid: laid(&overview),
    };
    let starts = (ui.session.overview_ui.counted).of(key, || shared::count(&overview));
    Some(shared::Grid::new(overview, starts))
}

/// What decides how many rows each block lays out.
fn laid(overview: &Overview) -> u64 {
    let mut hash = DefaultHasher::new();
    for block in &overview.blocks {
        match block {
            Block::Head(page) => page.hash(&mut hash),
            Block::Task(task, body, open) => (&task.title, body, open).hash(&mut hash),
            Block::Plan(open) => {
                let plan = &overview.seen.open.plan;
                let summary = plan.summary.as_ref().map(|one| &one.text);
                (open, summary, plan.steps.len()).hash(&mut hash);
            }
            Block::Repos(count, open) => (count, open).hash(&mut hash),
            Block::Repo(repo, held, open) => (&repo.id, held.len(), open).hash(&mut hash),
        }
    }
    hash.finish()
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
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.blocks.len()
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

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        let mut out = Out {
            rows: Vec::new(),
            seen: &self.seen,
            head: (self.key(at), 0),
        };
        match &self.blocks[at] {
            Block::Head(page) => head::rows(&mut out, *page),
            Block::Task(task, body, open) => out.task(task, *body, *open),
            Block::Plan(open) => plan::rows(&mut out, *open),
            Block::Repos(count, open) => {
                let title = format!("REPOS · {count}");
                let named = Named {
                    key: REPOS,
                    title: &title,
                    role: Role::Faint,
                    open: *open,
                };
                out.push(ruled(named, Vec::new(), (out.seen.cols, out.head)));
            }
            Block::Repo(repo, held, open) => repo::rows(&mut out, repo, held, *open),
        }
        out.rows
    }
}

/// The rows a block lays out, what they need, and the block's first row.
pub(super) struct Out<'a, 's> {
    rows: Vec<Row<'a>>,
    seen: &'s Seen<'a>,
    head: RowKey,
}

impl<'a> Out<'a, '_> {
    pub(super) fn push(&mut self, row: Row<'a>) {
        self.rows.push(row);
    }

    /// A row that folds the section `key` back to the block's first row.
    pub(super) fn folding(&mut self, mut row: Row<'a>, key: &str) {
        row.fold = Some(self.fold(key));
        self.rows.push(row);
    }

    pub(super) fn fold(&self, key: &str) -> Fold {
        let target = Target::CardFold(key.to_string());
        Fold {
            target,
            head: self.head,
        }
    }

    /// `text` as Markdown rows past the inset, each folding the section `key`.
    pub(super) fn prose(&mut self, text: &str, role: Role, key: &str) {
        let cols = self.seen.cols.saturating_sub(INSET).max(1);
        let rows = self.seen.said.of(text, cols);
        for one in rows.iter() {
            self.folding(prose::row(one, role, INSET), key);
        }
    }

    fn task(&mut self, task: &'a Task, body: Option<&str>, open: bool) {
        let title = format!("TASK · {}", task.short_id);
        let named = Named {
            key: TASK,
            title: &title,
            role: Role::Faint,
            open,
        };
        self.push(ruled(named, Vec::new(), (self.seen.cols, self.head)));
        if open {
            for piece in wrap(&task.title, self.seen.cols - INSET) {
                let mut row = Row::blank();
                row.to(INSET).push(Span::named(piece, Role::Text));
                self.folding(row, TASK);
            }
            if let Some(text) = body {
                self.folding(Row::blank(), TASK);
                self.prose(text, Role::Muted, TASK);
            }
        }
        self.push(Row::blank());
    }
}

//! The Overview on a grid: the head, the task, the plan, then each repo with its worktrees.

use std::hash::{DefaultHasher, Hash, Hasher};

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::{Repo, Step, Task, Worktree};
use groove_ui_kit::base::style::Role;

use crate::Ui;
use crate::views::grid::{self as shared, Blocks, Rows, Said};
use crate::views::session::agent_pane::grid::wrap;
use crate::views::session::cards;
use crate::views::session::plan::Planning;

mod plan;

pub use crate::views::grid::Held;

/// The cells a section's rows stand in from its rule.
pub(crate) const INSET: usize = 2;
/// The cells a worktree's row stands in.
pub(crate) const TREE: usize = 4;

pub(crate) const TASK: &str = "task";
pub(crate) const PLAN: &str = "plan";
pub(crate) const REPOS: &str = "repos";

/// What one row of the grid shows.
#[derive(Clone)]
pub(crate) enum Line<'a> {
    Blank,
    /// The session's mark and title, then what opens its task's page.
    Head(Option<&'a str>),
    Rule(Rule<'a>),
    Title(String),
    Words(String, Role),
    /// Markdown's row `at`, in `role`.
    Prose(Rows, usize, Role),
    /// When the summary was written, and what RESUME changed.
    Summed,
    Meter,
    /// A step, the one being typed over it, and whether a carried step lands above or below.
    Step(&'a Step, Option<&'a Planning>, (bool, bool)),
    /// `+ add a step`, or the step being typed.
    Add(Option<&'a Planning>),
    Repo(&'a Repo, bool),
    Worktree(&'a Worktree),
}

/// A section's rule.
#[derive(Clone, Copy)]
pub(crate) enum Rule<'a> {
    Task(&'a Task, bool),
    Plan(bool),
    Repos(usize, bool),
}

/// What a row's keys act on.
#[derive(Clone, Copy)]
pub(crate) enum Owner<'a> {
    Nothing,
    Head(Option<&'a str>),
    /// A section, by its fold's key.
    Section(&'a str),
    Plan,
    Step(&'a Step),
    Add,
    Worktree(&'a Worktree),
}

pub(crate) struct Row<'a> {
    pub line: Line<'a>,
    pub owner: Owner<'a>,
}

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
    pub open: &'a Open,
    pub planning: Option<&'a Planning>,
    /// Where a carried step would land.
    pub drop: Option<usize>,
    pub said: &'a Said,
    pub cols: usize,
}

/// The width, then what the rows are laid out from, hashed.
#[derive(Debug, Clone, PartialEq)]
pub struct Key {
    cols: usize,
    laid: u64,
}

/// The selected session's Overview at `cols` characters.
pub(crate) fn of<'a>(app: &'a AppState, ui: &'a Ui, open: &'a Open, cols: usize) -> Grid<'a> {
    let carried = matches!(ui.held, Some(crate::Held::Step { .. }));
    let seen = Seen {
        open,
        planning: ui.session.planning.as_ref(),
        drop: ui.session.step_drop.filter(|_| carried),
        said: &ui.session.overview_ui.said,
        cols: cols.max(TREE + 1),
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
    shared::Grid::new(overview, starts)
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

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        let mut out = Out {
            rows: Vec::new(),
            seen: &self.seen,
        };
        match &self.blocks[at] {
            Block::Head(page) => {
                out.push(Line::Head(*page), Owner::Head(*page));
                out.push(Line::Blank, Owner::Nothing);
            }
            Block::Task(task, body, open) => out.task(task, *body, *open),
            Block::Plan(open) => plan::rows(&mut out, *open),
            Block::Repos(count, open) => {
                let rule = Line::Rule(Rule::Repos(*count, *open));
                out.push(rule, Owner::Section(REPOS));
            }
            Block::Repo(repo, held, open) => out.repo(repo, held, *open),
        }
        out.rows
    }
}

/// The rows a block lays out, and what they need.
pub(super) struct Out<'a, 's> {
    rows: Vec<Row<'a>>,
    seen: &'s Seen<'a>,
}

impl<'a> Out<'a, '_> {
    pub(super) fn push(&mut self, line: Line<'a>, owner: Owner<'a>) {
        self.rows.push(Row { line, owner });
    }

    fn task(&mut self, task: &'a Task, body: Option<&str>, open: bool) {
        let owner = Owner::Section(TASK);
        self.push(Line::Rule(Rule::Task(task, open)), owner);
        if open {
            for piece in wrap(&task.title, self.seen.cols - INSET) {
                self.push(Line::Title(piece), owner);
            }
            if let Some(text) = body {
                self.push(Line::Blank, owner);
                self.prose(text, Role::Muted, owner);
            }
        }
        self.push(Line::Blank, Owner::Nothing);
    }

    /// `text` as Markdown rows past the inset.
    pub(super) fn prose(&mut self, text: &str, role: Role, owner: Owner<'a>) {
        let cols = self.seen.cols.saturating_sub(INSET).max(1);
        let rows = self.seen.said.of(text, cols);
        for at in 0..rows.len() {
            self.push(Line::Prose(rows.clone(), at, role), owner);
        }
    }

    fn repo(&mut self, repo: &'a Repo, held: &[&'a Worktree], open: bool) {
        let owner = Owner::Section(repo.id.as_str());
        self.push(Line::Repo(repo, open), owner);
        if open && held.is_empty() {
            self.push(Line::Words("No worktree.".into(), Role::Faint), owner);
        }
        if open {
            for one in held {
                self.push(Line::Worktree(one), Owner::Worktree(one));
            }
        }
        self.push(Line::Blank, Owner::Nothing);
    }
}

impl Row<'_> {
    /// What `y` copies of the row.
    pub(crate) fn text(&self) -> String {
        match &self.line {
            Line::Title(text) | Line::Words(text, _) => text.clone(),
            Line::Prose(rows, row, _) => rows[*row]
                .spans
                .iter()
                .map(|one| one.text.as_str())
                .collect(),
            Line::Step(step, ..) => step.text.clone(),
            Line::Repo(repo, _) => repo.project.clone(),
            Line::Worktree(one) => one.branch.clone(),
            _ => String::new(),
        }
    }
}

//! The finder: one box over the window that finds files, sessions and worktrees.

mod rows;

use groove_controllers::{AppState, Command, workspace};
use groove_types::{SessionId, WorktreeId};
use groove_ui_kit::widgets::Field;

use crate::input::Key;
pub use rows::{Hit, Line, lines};

/// What the finder searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    Files,
    Sessions,
    Worktrees,
}

impl Source {
    pub const ALL: [Source; 3] = [Source::Files, Source::Sessions, Source::Worktrees];

    pub fn label(self) -> &'static str {
        match self {
            Source::Files => "files",
            Source::Sessions => "sessions",
            Source::Worktrees => "worktrees",
        }
    }

    fn stepped(self, back: bool) -> Self {
        let at = Self::ALL.iter().position(|one| *one == self).unwrap_or(0);
        let len = Self::ALL.len();
        match back {
            true => Self::ALL[(at + len - 1) % len],
            false => Self::ALL[(at + 1) % len],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Finder {
    pub query: Field,
    pub source: Source,
    /// The hit under the cursor, counted over the hits alone.
    pub selected: usize,
    /// The files ticked to open together.
    pub ticked: Vec<String>,
}

/// What a pick asks of the window once the box closes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Picked {
    Files(Vec<String>),
    Session(SessionId),
    Worktree(SessionId, WorktreeId),
}

#[derive(Debug, Default)]
pub struct Outcome {
    pub commands: Vec<Command>,
    pub close: bool,
    pub picked: Option<Picked>,
}

impl Finder {
    /// The box on `source`, with what it reads before a letter is typed.
    pub fn on(source: Source) -> (Self, Vec<Command>) {
        let finder = Self {
            source,
            ..Self::default()
        };
        (
            finder,
            vec![Command::Workspace(workspace::Command::ListPaths)],
        )
    }

    pub fn hits(&self, app: &AppState) -> Vec<Hit> {
        lines(app, self.source, self.query.text())
            .into_iter()
            .filter_map(|line| match line {
                Line::Hit(hit) => Some(hit),
                Line::Head(..) => None,
            })
            .collect()
    }

    pub fn key(&mut self, (key, shift): (Key, bool), app: &AppState) -> Outcome {
        let count = self.hits(app).len();
        match key {
            Key::Char(' ') if self.source == Source::Files => self.tick(app),
            Key::Char(c) => self.typed(|query| query.insert(c)),
            Key::Backspace => self.typed(Field::backspace),
            Key::Delete => self.typed(Field::delete),
            Key::Left => self.query.left(),
            Key::Right => self.query.right(),
            Key::Tab => self.switch(self.source.stepped(shift)),
            Key::Down => self.selected = (self.selected + 1).min(count.saturating_sub(1)),
            Key::Up => self.selected = self.selected.saturating_sub(1),
            Key::Enter => return self.enter(app),
            Key::Escape => {
                return Outcome {
                    close: true,
                    ..Outcome::default()
                };
            }
            _ => {}
        }
        Outcome {
            commands: self.peek(app),
            ..Outcome::default()
        }
    }

    pub fn switch(&mut self, source: Source) {
        (self.source, self.selected) = (source, 0);
    }

    fn typed(&mut self, edit: impl FnOnce(&mut Field)) {
        edit(&mut self.query);
        self.selected = 0;
    }

    fn tick(&mut self, app: &AppState) {
        let Some(hit) = self.hits(app).into_iter().nth(self.selected) else {
            return;
        };
        match self.ticked.iter().position(|one| *one == hit.key) {
            Some(at) => drop(self.ticked.remove(at)),
            None => self.ticked.push(hit.key),
        }
    }

    /// The file under the cursor read for the preview, when it is one.
    pub fn peek(&self, app: &AppState) -> Vec<Command> {
        let hit = self.hits(app).into_iter().nth(self.selected);
        let file = hit.filter(|_| self.source == Source::Files);
        let peek = |hit: Hit| workspace::Command::Peek { path: hit.key };
        file.map(|hit| Command::Workspace(peek(hit)))
            .into_iter()
            .collect()
    }

    fn enter(&mut self, app: &AppState) -> Outcome {
        let hit = self.hits(app).into_iter().nth(self.selected);
        let picked = match (self.source, hit) {
            (Source::Files, _) if !self.ticked.is_empty() => {
                Some(Picked::Files(self.ticked.clone()))
            }
            (Source::Files, Some(hit)) => Some(Picked::Files(vec![hit.key])),
            (Source::Sessions, Some(hit)) => Some(Picked::Session(SessionId::new(hit.key))),
            (Source::Worktrees, Some(hit)) => hit
                .session
                .map(|session| Picked::Worktree(session, WorktreeId::new(hit.key))),
            (_, None) => None,
        };
        Outcome {
            close: picked.is_some(),
            picked,
            ..Outcome::default()
        }
    }
}

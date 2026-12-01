//! The finder: one box over the window that finds files, sessions and worktrees.

mod kube;
mod recent;
mod rows;

use groove_controllers::{AppState, Command, workspace};
use groove_types::{SessionId, WorktreeId};
use groove_ui_kit::widgets::Field;

use crate::input::Key;
pub use kube::{context_lines, drawn as kube_lines, namespace_lines, ticked as kube_ticked};
pub use recent::{Recent, remember};
pub use rows::{Hit, Line, lines, listed_paths};

/// What the finder searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Source {
    #[default]
    Files,
    Text,
    Commits,
    Sessions,
    Worktrees,
    Cluster,
    Kinds,
}

impl Source {
    pub const ALL: [Source; 7] = [
        Source::Files,
        Source::Text,
        Source::Commits,
        Source::Sessions,
        Source::Worktrees,
        Source::Cluster,
        Source::Kinds,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Source::Files => "files",
            Source::Text => "text",
            Source::Commits => "commits",
            Source::Sessions => "sessions",
            Source::Worktrees => "worktrees",
            Source::Cluster => "cluster",
            Source::Kinds => "kinds",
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
    /// The input of the sources that share one, cleared on a switch.
    pub query: Field,
    /// FILES' own input, which also narrows the files TEXT searches.
    pub paths: Field,
    /// TEXT's own input.
    pub text: Field,
    pub source: Source,
    /// The hit under the cursor, counted over the hits alone.
    pub selected: usize,
    /// The files ticked to open together.
    pub ticked: Vec<String>,
    /// CLUSTER's cursor stands in the namespaces column.
    pub side: bool,
    /// The context the namespaces column stands on, while the cursor is there.
    pub held: Option<String>,
    /// What each source had picked lately, newest first.
    pub recent: Recent,
}

/// What a pick asks of the window once the box closes.
#[derive(Debug, Clone, PartialEq)]
pub enum Picked {
    Files(Vec<String>),
    /// A file opened at a line, counted from 1.
    At(String, u32),
    Commit(String),
    /// A context or a namespace chosen as the scope panel chose it.
    Scope(
        crate::views::session::resources::ScopeLine,
        crate::views::session::resources::How,
    ),
    /// A kind listed, by its choice's value.
    Kind(String),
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
    pub fn on(source: Source, app: &AppState) -> (Self, Vec<Command>) {
        let finder = Self {
            source,
            ..Self::default()
        };
        let mut asked = vec![Command::Workspace(workspace::Command::ListPaths)];
        asked.extend(finder.asked(app));
        (finder, asked)
    }

    pub fn recent_of(&self, source: Source) -> &[String] {
        self.recent
            .get(&source)
            .map(Vec::as_slice)
            .unwrap_or_default()
    }

    /// The input the source types in.
    pub fn input(&self) -> &Field {
        match self.source {
            Source::Files => &self.paths,
            Source::Text => &self.text,
            _ => &self.query,
        }
    }

    pub fn paste(&mut self, text: &str) {
        self.typed(|input| input.paste(text));
    }

    fn input_mut(&mut self) -> &mut Field {
        match self.source {
            Source::Files => &mut self.paths,
            Source::Text => &mut self.text,
            _ => &mut self.query,
        }
    }

    /// What the source reads to answer: the commits, or the lines that hold the text in the files
    /// FILES lists.
    pub fn asked(&self, app: &AppState) -> Vec<Command> {
        let ask = match self.source {
            Source::Commits => workspace::Command::ListCommits,
            Source::Text => workspace::Command::SearchText {
                needle: self.text.text().trim().to_string(),
                only: rows::listed_paths(app, self.paths.text()),
            },
            _ => return self.kube_asked(app),
        };
        vec![Command::Workspace(ask)]
    }

    pub fn hits(&self, app: &AppState) -> Vec<Hit> {
        if self.source == Source::Cluster {
            return self.cluster_hits(app);
        }
        lines(
            app,
            self.source,
            self.input().text(),
            self.recent_of(self.source),
        )
        .into_iter()
        .filter_map(|line| match line {
            Line::Hit(hit) => Some(hit),
            Line::Head(..) => None,
        })
        .collect()
    }

    pub fn key(&mut self, (key, shift): (Key, bool), app: &AppState) -> Outcome {
        let count = self.hits(app).len();
        let mut asked = Vec::new();
        let before = (self.source, self.input().text().to_string());
        match key {
            Key::Char(' ') if self.source == Source::Files => self.tick(app),
            Key::Char(' ') if self.source == Source::Cluster => return self.spaced(app),
            Key::Left | Key::Right if self.source == Source::Cluster => {
                self.arrowed(app, key == Key::Right);
            }
            Key::Char(c) => self.typed(|query| query.insert(c)),
            Key::Backspace => self.typed(Field::backspace),
            Key::Delete => self.typed(Field::delete),
            Key::Left => self.input_mut().left(),
            Key::Right => self.input_mut().right(),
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
        let moved = before != (self.source, self.input().text().to_string());
        if moved && (before.0 != self.source || self.source == Source::Text) {
            asked = self.asked(app);
        }
        asked.extend(self.peek(app));
        Outcome {
            commands: asked,
            ..Outcome::default()
        }
    }

    /// Another source up; the shared input starts empty.
    pub fn switch(&mut self, source: Source) {
        if source != self.source {
            self.query = Field::default();
        }
        (self.source, self.selected) = (source, 0);
    }

    fn typed(&mut self, edit: impl FnOnce(&mut Field)) {
        edit(self.input_mut());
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

    /// The file under the cursor read for the preview, a found line a little under its top.
    pub fn peek(&self, app: &AppState) -> Vec<Command> {
        let Some(hit) = self.hits(app).into_iter().nth(self.selected) else {
            return Vec::new();
        };
        let peek = match (self.source, hit.line) {
            (Source::Files, _) => workspace::Command::Peek {
                path: hit.key,
                from: 0,
            },
            (Source::Text, Some(line)) => {
                let from = (line as usize).saturating_sub(rows::ABOVE + 1);
                workspace::Command::Peek {
                    path: hit.key.clone(),
                    from,
                }
            }
            _ => return Vec::new(),
        };
        vec![Command::Workspace(peek)]
    }

    fn enter(&mut self, app: &AppState) -> Outcome {
        if self.source == Source::Cluster {
            return self.entered(app);
        }
        let hit = self.hits(app).into_iter().nth(self.selected);
        let picked = match (self.source, hit) {
            (Source::Files, _) if !self.ticked.is_empty() => {
                Some(Picked::Files(self.ticked.clone()))
            }
            (Source::Files, Some(hit)) => Some(Picked::Files(vec![hit.key])),
            (Source::Text, Some(hit)) => hit.line.map(|line| Picked::At(hit.key.clone(), line)),
            (Source::Commits, Some(hit)) => Some(Picked::Commit(hit.key)),
            (Source::Kinds, Some(hit)) => Some(Picked::Kind(hit.key)),
            (Source::Cluster, _) => None,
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

//! A session's plan: its steps, which the user and the agent edit, and RESUME's summary.

use crate::Timestamp;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
    You,
    Agent,
    Resume,
}

impl Author {
    pub fn label(self) -> &'static str {
        match self {
            Author::You => "you",
            Author::Agent => "the agent",
            Author::Resume => "resume",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepState {
    #[default]
    Open,
    /// The one the agent works on.
    Now,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Step {
    pub id: u32,
    pub text: String,
    pub state: StepState,
    /// Who added it, or ticked it last.
    pub by: Author,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// A step added before `before`, at the end without one.
    Add {
        text: String,
        before: Option<u32>,
    },
    Tick(u32),
    Untick(u32),
    /// The step the agent works on; the one before it goes back to open.
    Start(u32),
    Edit {
        id: u32,
        text: String,
    },
    /// A step moved before `before`, to the end without one.
    Move {
        id: u32,
        before: Option<u32>,
    },
    Remove(u32),
}

/// The summary RESUME wrote last.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Summary {
    pub text: String,
    pub written_at: Timestamp,
    /// The conversation's turns when it was written, when the conversation was read.
    pub turns: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Plan {
    pub summary: Option<Summary>,
    pub steps: Vec<Step>,
    /// Who changed the steps last, and when.
    pub edited: Option<(Author, Timestamp)>,
    /// The steps before RESUME last changed them, kept for UNDO until anyone else changes them.
    pub before: Option<Vec<Step>>,
}

impl Plan {
    /// How many steps are done, out of all.
    pub fn progress(&self) -> (usize, usize) {
        let done = self.steps.iter().filter(|one| one.state == StepState::Done);
        (done.count(), self.steps.len())
    }

    /// The ops applied in order by `by`; none applied when one names no step.
    pub fn apply(&mut self, ops: &[Op], by: Author, now: Timestamp) -> Result<(), String> {
        let mut steps = self.steps.clone();
        for op in ops {
            applied(&mut steps, op, by)?;
        }
        if steps == self.steps {
            return Ok(());
        }
        let was = std::mem::replace(&mut self.steps, steps);
        self.before = (by == Author::Resume).then_some(was);
        self.edited = Some((by, now));
        Ok(())
    }

    /// The steps as they stood before RESUME's last change; false when there is none to undo.
    pub fn undo(&mut self, now: Timestamp) -> bool {
        let Some(before) = self.before.take() else {
            return false;
        };
        self.steps = before;
        self.edited = Some((Author::You, now));
        true
    }

    /// How many steps RESUME's last change ticked and added.
    pub fn resumed(&self) -> Option<(usize, usize)> {
        let before = self.before.as_ref()?;
        let was = |id: u32| before.iter().find(|one| one.id == id);
        let ticked = self.steps.iter().filter(|one| {
            one.state == StepState::Done && was(one.id).is_some_and(|w| w.state != StepState::Done)
        });
        let added = self.steps.iter().filter(|one| was(one.id).is_none());
        Some((ticked.count(), added.count()))
    }
}

fn applied(steps: &mut Vec<Step>, op: &Op, by: Author) -> Result<(), String> {
    let set = |steps: &mut Vec<Step>, id: u32, state: StepState| -> Result<(), String> {
        let i = at(steps, id)?;
        (steps[i].state, steps[i].by) = (state, by);
        Ok(())
    };
    match op {
        Op::Add { text, before } => {
            let text = cleaned(text)?;
            let id = steps
                .iter()
                .map(|one| one.id)
                .max()
                .map_or(1, |top| top + 1);
            let state = StepState::Open;
            placed(
                steps,
                Step {
                    id,
                    text,
                    state,
                    by,
                },
                *before,
            )?;
        }
        Op::Tick(id) => set(steps, *id, StepState::Done)?,
        Op::Untick(id) => set(steps, *id, StepState::Open)?,
        Op::Start(id) => {
            at(steps, *id)?;
            let working = steps.iter_mut().filter(|one| one.state == StepState::Now);
            working.for_each(|one| one.state = StepState::Open);
            set(steps, *id, StepState::Now)?;
        }
        Op::Edit { id, text } => {
            let i = at(steps, *id)?;
            steps[i].text = cleaned(text)?;
        }
        Op::Move { id, before } => {
            let step = steps.remove(at(steps, *id)?);
            placed(steps, step, *before)?;
        }
        Op::Remove(id) => drop(steps.remove(at(steps, *id)?)),
    }
    Ok(())
}

fn at(steps: &[Step], id: u32) -> Result<usize, String> {
    let found = steps.iter().position(|one| one.id == id);
    found.ok_or_else(|| format!("no step {id}"))
}

/// The step put before `before`, at the end without one.
fn placed(steps: &mut Vec<Step>, step: Step, before: Option<u32>) -> Result<(), String> {
    let i = before
        .map(|b| at(steps, b))
        .transpose()?
        .unwrap_or(steps.len());
    steps.insert(i, step);
    Ok(())
}

/// The text on one line, its spaces collapsed; an empty one refused.
fn cleaned(text: &str) -> Result<String, String> {
    let one = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match one.is_empty() {
        true => Err("a step needs words".to_string()),
        false => Ok(one),
    }
}

//! The sync running, or the last one, on rows: its progress, then each stage under its rule.

use groove_types::{AppPart, Operation};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Bar;

use super::super::opened::Opened;
use super::stages::{Stage, State, Step, stages};
use super::{argo, managed};
use crate::columns::Widths;
use crate::hit::Target;
use crate::views::grid::{Fold, Ground, Itemed, Look, Row, Span, Table, key_of, whole};

const LABELS: [&str; 4] = ["STATE", "KIND", "NAME", "STATUS"];
/// The cells the progress bar takes.
const BAR: usize = 24;

/// What a step's row opens, when its object is known.
pub(super) type Opens<'o> = &'o dyn Fn(&Step) -> Option<Target>;

/// The header, the progress, then a block a stage: its rule, its steps unless folded, a blank.
pub(super) fn blocks<'a>(
    (tab, part): (&Opened, &'a AppPart),
    cols: usize,
    (dragged, opens): (Option<&Widths>, Opens),
) -> Vec<(u64, Itemed<'a>)> {
    let mut stages = stages(part);
    for stage in &mut stages {
        managed::order(&mut stage.steps, tab, key);
    }
    let cells: Vec<Vec<Span>> = stages.iter().flat_map(|one| &one.steps).map(step).collect();
    let table = Table::over(&LABELS, &cells, (dragged, 2, cols));
    let mut out = vec![(managed::HEAD, whole(vec![managed::header(&table, tab)]))];
    let Some(operation) = &part.operation else {
        let said = Span::thin("no sync yet", Role::Faint);
        out.push((0, whole(vec![Row::of(vec![Span::gap(2), said])])));
        return out;
    };
    out.push((
        key_of("progress"),
        whole(progress(part, operation, &stages)),
    ));
    let mut cells = cells.into_iter();
    for stage in &stages {
        let said = cells.by_ref().take(stage.steps.len()).collect();
        out.push(staged((tab, stage), (cols, &table), said, opens));
    }
    out
}

/// The operation's row on its colour with a bar that fills resource by resource, then its message.
fn progress<'a>(part: &AppPart, operation: &Operation, stages: &[Stage]) -> Vec<Row<'a>> {
    let steps = stages.iter().flat_map(|stage| &stage.steps);
    let total = steps.clone().count().max(1);
    let done = steps.filter(|one| one.state == State::Done).count();
    let ground = argo::tint(part).map_or(Ground::Plain, Ground::Tint);
    let fill = Bar {
        fill: Some(done as f32 / total as f32),
        tick: None,
        role: Role::Working,
    };
    let mut first = Row::of(argo::stated(operation));
    first.end = vec![
        Span::bar(BAR, fill),
        Span::gap(2),
        Span::thin(format!("{done} of {total}"), Role::Text),
    ];
    let mut rows = vec![first];
    if !operation.message.is_empty() {
        let said = Span::thin(operation.message.clone(), Role::Muted);
        rows.push(Row::of(vec![Span::gap(2), said]));
    }
    for row in &mut rows {
        row.ground = ground;
    }
    rows.push(Row::blank());
    rows
}

/// The stage's rule, then its steps unless it is folded, then a blank.
fn staged<'a>(
    (tab, stage): (&Opened, &Stage),
    (cols, table): (usize, &Table),
    said: Vec<Vec<Span<'a>>>,
    opens: Opens,
) -> (u64, Itemed<'a>) {
    let open = !tab.folded(&stage.title, stage.settled());
    let target = Target::ResourceFold(stage.title.clone(), !open);
    let fold = Fold::new(Look::Rule(Role::Ghost), self::said(stage), (target, open));
    let mut seen = std::collections::HashSet::new();
    let mut step = |(one, said): (&Step, _)| {
        let mut row = table.row(said);
        row.target = opens(one);
        row.enter = row.target.clone();
        let mut id = key_of((&one.kind, &one.name));
        while !seen.insert(id) {
            id = key_of(id);
        }
        (id, vec![row])
    };
    let body = || stage.steps.iter().zip(said).map(&mut step).collect();
    let mut items = fold.items((cols, managed::RULE), body);
    items.push((managed::BLANK, vec![Row::blank()]));
    (key_of(&stage.title), items)
}

/// `⟳ wave 0 · 38  16 applied · 2 applying · 20 waiting`, each count in its colour.
fn said<'a>(stage: &Stage) -> Vec<Span<'a>> {
    let count = |state| stage.count(state);
    let (mark, role) = match () {
        _ if count(State::Failed) > 0 => (Mark::Unmet, Role::Bad),
        _ if count(State::Applying) > 0 => (Mark::Busy, Role::Working),
        _ if count(State::Waiting) == stage.steps.len() => (Mark::State, Role::Ghost),
        _ if count(State::Waiting) > 0 => (Mark::Busy, Role::Working),
        _ if count(State::Done) == 0 => (Mark::State, Role::Ghost),
        _ => (Mark::Met, Role::Ok),
    };
    let mut out = vec![
        Span::icon(mark, role),
        Span::gap(1),
        Span::named(stage.title.clone(), Role::Text),
        Span::thin(format!(" · {}", stage.steps.len()), Role::Faint),
    ];
    let states = [
        State::Failed,
        State::Done,
        State::Applying,
        State::Waiting,
        State::Skipped,
    ];
    for (at, state) in states.into_iter().filter(|one| count(*one) > 0).enumerate() {
        out.push(match at {
            0 => Span::gap(2),
            _ => Span::sign(" · ", Role::Ghost),
        });
        out.push(Span::thin(
            format!("{} {}", count(state), word(state)),
            tone(state),
        ));
    }
    out
}

/// Its state, its kind, its name, what it says; a hook run inside a wave says so for its kind.
fn step<'a>(one: &Step<'a>) -> Vec<Span<'a>> {
    let said = match one.state {
        State::Failed => Role::Bad,
        State::Applying => Role::Working,
        _ => Role::Muted,
    };
    let kind = match one.in_wave {
        true => Span::named("Sync Hook", Role::Merged),
        false => Span::thin(one.kind, Role::Faint),
    };
    vec![
        Span::thin(word(one.state), tone(one.state)),
        kind,
        Span::named(one.name, Role::Text),
        Span::thin(one.message, said),
    ]
}

/// What a column sorts a step by; its state by how far it got.
fn key(one: &Step, column: &str) -> String {
    match column {
        "STATE" => format!("{}", one.state as u8),
        "KIND" => one.kind.to_string(),
        "STATUS" => one.message.to_string(),
        _ => one.name.to_string(),
    }
}

fn tone(state: State) -> Role {
    match state {
        State::Failed => Role::Bad,
        State::Applying => Role::Working,
        State::Waiting => Role::Faint,
        State::Done => Role::Ok,
        State::Skipped => Role::Ghost,
    }
}

fn word(state: State) -> &'static str {
    match state {
        State::Failed => "failed",
        State::Applying => "applying",
        State::Waiting => "waiting",
        State::Done => "applied",
        State::Skipped => "not in this sync",
    }
}

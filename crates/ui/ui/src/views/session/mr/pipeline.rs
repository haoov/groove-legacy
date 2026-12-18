//! The pipeline on the MR's sidebar: its row tinted in its state, then each stage folding over
//! its jobs, a failed stage open at first.

use groove_types::{CiJob, CiStage, CiState, CiStatus};
use groove_ui_kit::base::style::Role;

use super::MrAct;
use super::aside::ci_role;
use crate::Ui;
use crate::hit::Target;
use crate::views::grid::{Field, Fold, Ground, Itemed, Look, Out, Row, Span};
use crate::views::session::aside::rows::INDENT;

/// `PIPELINE · #8812`, `FIX` on a failed one of the user's, then each stage and its jobs.
pub(super) fn items<'a>(ui: &Ui, (ci, mine): (&CiStatus, bool), cols: usize) -> Itemed<'a> {
    let mut out = Out::new(&());
    out.item("pipeline");
    out.push(Row::blank());
    let mut head = Row::of(vec![Span::sign(named(ci).to_uppercase(), Role::Ghost)]);
    head.end = vec![Span::thin(ci.state.label(), ci_role(ci.state))];
    head.ground = tint(ci.state);
    out.push(head);
    if ci.state == CiState::Failed && mine {
        out.push(Field::act("fix", Target::MrAct(MrAct::FixCi)).row());
    }
    for stage in &ci.stages {
        let fold = staged(ui, stage);
        let (shown, back) = (fold.open, fold.back());
        let mut row = fold.head(cols);
        row.ground = tint(stage.state);
        out.item(("stage", &stage.name));
        out.push(row);
        for job in stage.jobs.iter().filter(|_| shown) {
            let mut row = jobbed(job);
            row.fold = Some(back.clone());
            out.item(("job", &job.id));
            out.push(row);
        }
    }
    out.itemed()
}

/// Whether the stage stands open: a failed one until folded, any other once opened.
fn open(ui: &Ui, stage: &CiStage) -> bool {
    let flipped = ui.session.stages.contains(&stage.name);
    (stage.state == CiState::Failed) != flipped
}

/// A stage's head, tinted in its state, its state at the end.
fn staged<'a>(ui: &Ui, stage: &CiStage) -> Fold<'a> {
    let said = vec![Span::named(stage.name.clone(), Role::Text)];
    let target = Target::StageFold(stage.name.clone());
    let head = Fold::new(Look::Node(0, Role::Faint), said, (target, open(ui, stage)));
    head.ended(vec![Span::thin(stage.state.label(), ci_role(stage.state))])
}

/// One job under its stage, its state at the end; enter opens its log.
fn jobbed<'a>(job: &CiJob) -> Row<'a> {
    let mut row = Row::blank();
    row.to(INDENT + 2);
    row.push(Span::thin(job.name.clone(), Role::Faint));
    row.end = vec![Span::thin(job.state.label(), ci_role(job.state))];
    if matches!(job.state, CiState::Failed | CiState::Running) {
        row.ground = tint(job.state);
    }
    row.target = Some(Target::MrAct(MrAct::OpenJob(
        job.id.clone(),
        job.name.clone(),
    )));
    row
}

/// The ground in the state's tint, none for a quiet state.
fn tint(state: CiState) -> Ground {
    match ci_role(state) {
        Role::Faint => Ground::Plain,
        role => Ground::Tint(role),
    }
}

/// `pipeline · #8812` where its page ends on its number.
fn named(ci: &CiStatus) -> String {
    let last = ci
        .url
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    match !last.is_empty() && last.chars().all(|c| c.is_ascii_digit()) {
        true => format!("pipeline · #{last}"),
        false => "pipeline".to_string(),
    }
}

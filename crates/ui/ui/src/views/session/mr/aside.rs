//! The MR's sidebar on the grid: its facts, then its pipeline.

use groove_controllers::AppState;
use groove_types::{CiState, ReviewState};
use groove_ui_kit::base::style::Role;

use super::MrAct;
use crate::Ui;
use crate::hit::Target;
use crate::views::grid::{Face, Itemed, Row, Span, key_of};
use crate::views::session::aside::rows::{NEAR, fact};

/// The blocks: the facts, the pipeline.
const FACTS: u64 = 0x4641_4354;
const PIPELINE: u64 = 0x5049_5045;

/// The stamps of what the rows read.
pub(crate) fn stamp(app: &AppState, ui: &Ui) -> u64 {
    let read = super::read(app).map(|one| one.revision.get());
    let held = (app.delivery.held_stamp(), app.session.selected_stamp());
    key_of((read, held, ui.session.stages.stamp()))
}

/// The job whose log the middle shows.
pub(crate) fn chosen(app: &AppState, ui: &Ui) -> Vec<Target> {
    let shown = ui.session.shows(crate::views::session::View::Job);
    let job = app.delivery.job.as_ref().filter(|_| shown);
    let open = |one: &groove_controllers::delivery_service::JobLog| {
        Target::MrAct(MrAct::OpenJob(one.id.clone(), one.name.clone()))
    };
    job.map(open).into_iter().collect()
}

pub(crate) fn blocks<'a>(app: &'a AppState, ui: &Ui, cols: usize) -> Vec<(u64, Itemed<'a>)> {
    let Some(read) = super::read(app) else {
        return Vec::new();
    };
    let details = &read.details;
    let review = details.review().map(said);
    let draft = details.draft.then_some("draft");
    let facts = [
        Some(("state", details.state.as_str(), Role::Accent)),
        draft.map(|one| ("draft", one, Role::Faint)),
        Some(("author", details.author.as_str(), Role::Text)),
        Some(("branch", details.source_branch.as_str(), Role::Text)),
        Some(("into", details.target_branch.as_str(), Role::Text)),
        review.map(|(word, role)| ("review", word, role)),
    ];
    let mut items: Itemed = linked(app).into_iter().collect();
    let fact =
        |(name, value, role): (&str, &'a str, Role)| (key_of(name), vec![fact(name, value, role)]);
    items.extend(facts.into_iter().flatten().map(fact));
    let mut out = vec![(FACTS, items)];
    if let Some(ci) = read.ci.as_ref() {
        let mine = read.details.mine;
        out.push((PIPELINE, super::pipeline::items(ui, (ci, mine), cols)));
    }
    out
}

/// `MR    !44`, the number opening the MR's page.
fn linked<'a>(app: &AppState) -> Option<(u64, Vec<Row<'a>>)> {
    let held = super::held(app)?;
    let mr = app.delivery.held(&held.id)?.mr.as_ref()?;
    let mut row = Row::of(vec![Span::sign("MR", Role::Ghost)]);
    row.to(NEAR);
    let number = format!("{}{}", mr.forge.sigil(), mr.remote_id);
    let link = Span::thin(number, Role::Accent).face(Face::Link);
    row.push(link.on(Target::MrPage(mr.url.clone())));
    row.enter = Some(Target::MrPage(mr.url.clone()));
    Some((key_of("mr"), vec![row]))
}

/// Where its review stands, in its colour.
fn said(state: ReviewState) -> (&'static str, Role) {
    match state {
        ReviewState::Approved => ("approved", Role::Ok),
        ReviewState::ChangesRequested => ("changes asked", Role::Bad),
        ReviewState::Commented => ("commented", Role::Muted),
        ReviewState::Requested => ("asked", Role::Attention),
    }
}

/// A pipeline's colour: green passed, red failed, blue while it runs, faint else.
pub(crate) fn ci_role(state: CiState) -> Role {
    match state {
        CiState::Success => Role::Ok,
        CiState::Failed => Role::Bad,
        CiState::Pending | CiState::Running => Role::Working,
        _ => Role::Faint,
    }
}

//! A pipeline job's log: a band naming the job, its sections, then its lines.

use groove_controllers::AppState;
use groove_controllers::delivery_service::{JobLog, Snapshot};
use groove_types::{CiJob, CiState};
use groove_ui_kit::base::style::Role;

use super::{Log, Stream, revision};
use crate::Ui;
use crate::hit::Target;
use crate::views::grid::{Choice, Field, Row, Span, key_of};
use crate::views::session::diff::wrapping::wrap_of;
use crate::views::session::mr::MrAct;
use crate::views::session::mr::aside::ci_role;

/// The open job's log, its rows wrapped to `cols` while lines wrap.
pub(super) fn stream<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Stream<'a>> {
    let job = app.delivery.job.as_ref()?;
    let read = crate::views::session::mr::read(app)?;
    let found = of(read, &job.id);
    let mut head = vec![band(job, read, found)];
    head.extend(sections(job));
    ui.session.kept.wrapping.measured(cols);
    let log = log(app, ui);
    let said = log.is_none().then(|| waiting(job));
    let state = found.map(|(_, one)| one.state.label());
    let head_stamp = (
        &job.id,
        job.shown,
        job.sections.len(),
        &read.number,
        read.details.mine,
        state,
    );
    Some(Stream {
        revision: revision(key_of((head_stamp, app.config.revision)), log.as_ref()),
        head,
        log,
        said,
    })
}

/// The open job's log, once it is read.
pub(super) fn log<'a>(app: &'a AppState, ui: &'a Ui) -> Option<Log<'a>> {
    let job = app.delivery.job.as_ref()?;
    Some(Log {
        buffer: job.buffer.as_ref()?,
        key: key_of((&job.id, job.shown)),
        first: 0,
        tagged: false,
        wrap: wrap_of(app, ui),
    })
}

/// `← MR`, the job, its stage, then its state and `FIX` while it failed on one's own MR.
fn band(job: &JobLog, read: &Snapshot, found: Option<(&str, &CiJob)>) -> Row<'static> {
    let back = Target::MrAct(MrAct::CloseJob);
    let mut row = Row::of(vec![
        Span::named("← MR", Role::Muted).on(back).lit(),
        Span::gap(3),
        Span::named(job.name.clone(), Role::Text),
    ]);
    let Some((stage, one)) = found else {
        return row;
    };
    row.push(Span::gap(2));
    row.push(Span::thin(
        format!("{stage} · !{}", read.number),
        Role::Ghost,
    ));
    if read.details.mine && one.state == CiState::Failed {
        row.end
            .extend(Field::act("FIX", Target::MrAct(MrAct::FixCi)).spans());
        row.end.push(Span::gap(3));
    }
    row.end
        .push(Span::named(one.state.label(), ci_role(one.state)));
    row
}

/// `ALL`, then a choice a section, while the log has sections.
fn sections(job: &JobLog) -> Option<Row<'static>> {
    if job.sections.is_empty() {
        return None;
    }
    let all = std::iter::once(("ALL".to_string(), None));
    let each = job.sections.iter().enumerate();
    let each = each.map(|(at, (name, _))| (name.to_uppercase(), Some(at)));
    let choices = all.chain(each).map(|(label, one)| {
        Choice::new(
            label,
            one == job.shown,
            Target::MrAct(MrAct::JobSection(one)),
        )
    });
    Some(Field::Choice(choices.collect()).row())
}

/// The job by its id, with the name of the stage it runs in.
pub(crate) fn of<'a>(read: &'a Snapshot, id: &str) -> Option<(&'a str, &'a CiJob)> {
    let stages = read.ci.as_ref()?.stages.iter();
    stages
        .flat_map(|stage| stage.jobs.iter().map(move |job| (stage.name.as_str(), job)))
        .find(|(_, job)| job.id == id)
}

/// Why no line shows yet: the log read, or refused.
fn waiting(job: &JobLog) -> Row<'static> {
    match &job.failed {
        Some(failed) => Field::state(failed.clone(), Role::Bad).row(),
        None => Field::state("Reading the log…", Role::Faint).row(),
    }
}

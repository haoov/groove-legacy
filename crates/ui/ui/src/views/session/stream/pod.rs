//! A pod's log: the object's band, then the containers, the run and the range it reads, then its lines.

use groove_controllers::AppState;
use groove_controllers::cluster_service::{CAP, Log as Read, Streaming};
use groove_types::{LogSource, PodPart};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;

use super::{Log, Stream, revision};
use crate::Ui;
use crate::hit::Target;
use crate::views::grid::{Choice, Field, Row, Span, key_of};
use crate::views::session::diff::wrapping::wrap_of;
use crate::views::session::resources::{
    ObjectView, Opened, RANGES, first_container, log_key, object_band,
};

/// The open pod's log, its rows wrapped to `cols` while lines wrap.
pub(super) fn stream<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Stream<'a>> {
    let tab = ui.session.resources.tab()?;
    let pod = tab.link.read(app)?.pod.as_deref()?;
    let key = log_key(app, tab)?;
    let read = app.cluster.store.logs.get(&key);
    let view = ui.session.object_view().unwrap_or(ObjectView::Logs);
    ui.session.kept.wrapping.measured(cols);
    let log = log(app, ui);
    let below = log
        .as_ref()
        .filter(|_| !tab.logs.following)
        .map_or(0, |one| {
            one.below(ui.session.scroll(), tab.logs.sight.get())
        });
    let head = vec![object_band(app, (tab, view)), bar(tab, pod, (read, below))];
    let said = log.is_none().then(|| waiting(read));
    let head_stamp = (
        key_of(&key),
        app.cluster.stamp(),
        app.config.revision,
        tab.logs.following,
        below,
    );
    Some(Stream {
        revision: revision(key_of(head_stamp), log.as_ref()),
        head,
        log,
        said,
    })
}

/// The open pod's log, once a line of it is read.
pub(super) fn log<'a>(app: &'a AppState, ui: &'a Ui) -> Option<Log<'a>> {
    let key = log_key(app, ui.session.resources.tab()?)?;
    let read = app
        .cluster
        .store
        .logs
        .get(&key)
        .filter(|one| one.lines() > 0)?;
    Some(Log {
        buffer: read.buffer(),
        key: key_of(&key),
        first: read.total - read.lines() as u64,
        tagged: key.source == LogSource::All,
        wrap: wrap_of(app, ui),
    })
}

/// The containers, the run and the range on the left; how the stream stands on the right.
fn bar(tab: &Opened, pod: &PodPart, (read, below): (Option<&Read>, usize)) -> Row<'static> {
    let chosen = tab.logs.source.clone();
    let chosen = chosen.or_else(|| first_container(pod).map(LogSource::Container));
    let mut choices: Vec<Choice> = pod
        .containers
        .iter()
        .map(|one| {
            let label = match one.init {
                true => format!("init · {}", one.name),
                false => one.name.clone(),
            };
            let source = LogSource::Container(one.name.clone());
            Choice::new(
                label,
                chosen.as_ref() == Some(&source),
                Target::LogSource(source),
            )
        })
        .collect();
    if pod.containers.len() > 1 {
        let on = chosen == Some(LogSource::All);
        choices.push(Choice::new(
            "ALL".into(),
            on,
            Target::LogSource(LogSource::All),
        ));
    }
    let mut row = Row::of(Field::Choice(choices).spans());
    row.push(Span::gap(3));
    row.spans.extend(run(tab, pod).spans());
    row.push(Span::gap(3));
    row.push(
        Span::named(range(tab), Role::Muted)
            .on(Target::LogRange)
            .lit(),
    );
    row.push(Span::icon(Mark::Down, Role::Muted).on(Target::LogRange));
    row.end = stands(tab, (read, below));
    row
}

/// The current run, and the previous one where a container restarted.
fn run(tab: &Opened, pod: &PodPart) -> Field<'static> {
    let restarted = pod.containers.iter().any(|one| one.restarts > 0);
    let previous = tab.logs.previous;
    let mut choices = vec![Choice::new(
        "CURRENT".into(),
        !previous,
        Target::LogPrevious(false),
    )];
    if restarted {
        choices.push(Choice::new(
            "PREVIOUS".into(),
            previous,
            Target::LogPrevious(true),
        ));
    }
    Field::Choice(choices)
}

/// The range read, as the picker names it.
fn range(tab: &Opened) -> String {
    let mut offered = RANGES.iter().zip(groove_types::LogRange::OFFERED);
    let label = offered
        .find(|(_, one)| *one == tab.logs.range)
        .map_or("", |(label, _)| *label);
    label.to_uppercase()
}

/// How the stream stands, how much it holds, and whether the view follows its end.
fn stands(tab: &Opened, (read, below): (Option<&Read>, usize)) -> Vec<Span<'static>> {
    let Some(read) = read else {
        return Vec::new();
    };
    let mut end = Vec::new();
    let said = match &read.state {
        Streaming::Failed(_) => Some(("not read", Role::Bad)),
        Streaming::Ended if tab.logs.previous => Some(("read to its end", Role::Faint)),
        Streaming::Ended => Some(("container stopped", Role::Faint)),
        _ => None,
    };
    if let Some((said, role)) = said {
        end.extend([Span::thin(said, role), Span::gap(3)]);
    }
    let held = groove_types::bytes(read.bytes() as f64);
    let cap = groove_types::bytes(CAP as f64);
    let lines = format!("{} lines · {held} of {cap}", read.lines());
    end.extend([Span::thin(lines, Role::Ghost), Span::gap(3)]);
    if !tab.logs.following {
        end.extend([
            Span::thin(format!("↓ {below} lines below"), Role::Warn),
            Span::gap(2),
        ]);
    }
    end.push(match tab.logs.following {
        true => Span::named("FOLLOWING", Role::Ok),
        false => Span::named("FOLLOW", Role::Warn)
            .on(Target::LogFollow)
            .lit(),
    });
    end
}

/// Why no line shows yet: the stream opening, refused, or empty.
fn waiting(read: Option<&Read>) -> Row<'static> {
    let (said, role) = match read.map(|one| &one.state) {
        Some(Streaming::Failed(why)) => (why.clone(), Role::Bad),
        Some(Streaming::Open | Streaming::Ended) => ("no line yet".to_string(), Role::Faint),
        _ => ("opening the logs…".to_string(), Role::Working),
    };
    Field::state(said, role).row()
}

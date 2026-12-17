//! A pod's containers as a table: a row each, unfolding into its image, usage, probes, ports and mounts.

use groove_types::{
    Container, PodPart, Pressure, State, Timestamp, Usage, bytes, cores, gauge, quantity,
};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Bar;

use super::super::opened::Opened;
use super::sections::age;
use crate::hit::Target;
use crate::views::grid::{Fold, Row, Span, tabled};
use crate::views::session::graphs::Metric;

/// How many cells a usage bar takes.
const BAR: usize = 8;

/// Where an unfolded row's lines start: under the name.
const NAMED: usize = 5;

/// A resource's bar against its limit, its text, its colour, and its line under an open row.
struct Metered {
    bar: Option<Bar>,
    text: String,
    role: Role,
    said: String,
}

/// Folded at first unless it is not ready; init containers start folded.
fn folded(tab: &Opened, one: &Container) -> bool {
    tab.folded(&key(one), one.init || one.ready)
}

fn key(one: &Container) -> String {
    format!("container/{}", one.name)
}

/// The header, then a row each container, the unfolded ones followed by their lines.
pub(super) fn rows(
    tab: &Opened,
    pod: &PodPart,
    usage: Option<&Usage>,
    now: Timestamp,
) -> Vec<Row<'static>> {
    let header = [
        "",
        "NAME",
        "STATE",
        "READY",
        "RESTARTS",
        "LAST ENDED",
        "CPU",
        "",
        "MEMORY",
    ];
    let mut cells = vec![header.map(|one| Span::sign(one, Role::Faint)).to_vec()];
    let used = |one: &Container| {
        let all = usage?.containers.iter();
        all.clone().find(|(name, ..)| *name == one.name).cloned()
    };
    let metered: Vec<_> = pod
        .containers
        .iter()
        .map(|one| {
            let used = used(one);
            let cpu = metered(&one.cpu, used.as_ref().map(|(_, cpu, _)| *cpu), cores);
            let memory = metered(
                &one.memory,
                used.as_ref().map(|(.., memory)| *memory),
                bytes,
            );
            (cpu, memory)
        })
        .collect();
    for (one, usage) in pod.containers.iter().zip(&metered) {
        cells.push(row(tab, one, usage, now));
    }
    let mut laid = tabled(cells).into_iter();
    let mut out = vec![Row::of(lead(laid.next().unwrap_or_default()))];
    for ((one, cells), usage) in pod.containers.iter().zip(laid).zip(metered) {
        let shut = folded(tab, one);
        let target = Target::ResourceFold(key(one), shut);
        let fold = Some(Fold {
            target: target.clone(),
            head: (0, 0),
        });
        let mut row = Row::of(lead(cells));
        (row.target, row.fold) = (Some(target), fold.clone());
        out.push(row);
        if !shut {
            out.extend(details(one, usage).into_iter().map(|mut row| {
                row.fold.clone_from(&fold);
                row
            }));
        }
    }
    out
}

fn lead(cells: Vec<Span<'static>>) -> Vec<Span<'static>> {
    let mut out = vec![Span::gap(2)];
    out.extend(cells);
    out
}

/// A container's cells: its fold, name, state, readiness, restarts, last end, then its usage.
fn row(
    tab: &Opened,
    one: &Container,
    (cpu, memory): &(Metered, Metered),
    now: Timestamp,
) -> Vec<Span<'static>> {
    let (said, role) = state(one);
    let name = match one.init {
        true => Span::named(format!("init · {}", one.name), Role::Faint),
        false => Span::named(one.name.clone(), Role::Text),
    };
    let ready = match (one.init, one.ready) {
        (true, _) => Span::sign("–", Role::Ghost),
        (false, true) => Span::icon(Mark::Met, Role::Ok),
        (false, false) => Span::icon(Mark::Unmet, Role::Bad),
    };
    let restarts = match one.restarts {
        0 => Role::Muted,
        _ => Role::Bad,
    };
    let charted = Target::ChartThis(one.name.clone(), Metric::Restarts);
    let mut out = vec![
        Span::folded(!folded(tab, one), Role::Ghost),
        name,
        Span::thin(said, role),
        ready,
        Span::thin(one.restarts.to_string(), restarts)
            .on(charted)
            .lit(),
        ended(one, now),
    ];
    for (metered, memory) in [(cpu, false), (memory, true)] {
        let target = Target::ContainerUsage(one.name.clone(), memory);
        let bar = match metered.bar {
            Some(bar) => Span::bar(BAR, bar),
            None => Span::gap(BAR),
        };
        out.push(bar.on(target.clone()));
        out.push(
            Span::thin(metered.text.clone(), metered.role)
                .on(target)
                .lit(),
        );
    }
    out
}

/// What an unfolded row holds, a line each; a second port or mount under an empty key.
fn details(one: &Container, (cpu, memory): (Metered, Metered)) -> Vec<Row<'static>> {
    let mut out = vec![("image", one.image.clone())];
    out.extend([("cpu", cpu.said), ("memory", memory.said)]);
    for (key, probe) in [("liveness", &one.liveness), ("readiness", &one.readiness)] {
        out.extend(probe.clone().map(|probe| (key, probe)));
    }
    for (key, values) in [("ports", &one.ports), ("mounts", &one.mounts)] {
        for (at, value) in values.iter().enumerate() {
            out.push((if at == 0 { key } else { "" }, value.clone()));
        }
    }
    let line = |(key, value): (&'static str, String)| {
        let copy = Target::ResourceCopy(value.clone(), None);
        Row::of(vec![
            Span::gap(NAMED),
            Span::sign(key, Role::Ghost),
            Span::gap(12 - key.len()),
            Span::thin(value, Role::Muted).on(copy).lit(),
        ])
    };
    out.into_iter().map(line).collect()
}

/// The usage's bar against the limit, the request a tick; its text, and its line.
fn metered(
    (request, limit): &(Option<String>, Option<String>),
    used: Option<f64>,
    write: fn(f64) -> String,
) -> Metered {
    let written = used.map(write);
    let or = |one: &Option<String>| one.clone().unwrap_or_else(|| "none".into());
    let said = format!(
        "{} used · {} request · {} limit",
        written.clone().unwrap_or_else(|| "–".into()),
        or(request),
        or(limit),
    );
    let read = |one: &Option<String>| one.as_deref().and_then(quantity);
    let Some(gauge) = gauge(read(request), read(limit), used) else {
        let text = "–".to_string();
        return Metered {
            bar: None,
            text,
            role: Role::Ghost,
            said,
        };
    };
    let role = match gauge.pressure {
        Pressure::Under => Role::Working,
        Pressure::Over => Role::Warn,
        Pressure::Near => Role::Bad,
    };
    let text = match (written, limit) {
        (Some(used), Some(limit)) => format!("{used} / {limit}"),
        (Some(used), None) => used,
        (None, Some(limit)) => format!("– / {limit}"),
        (None, None) => "–".into(),
    };
    let part = |one: Option<f64>| one.map(|part| part as f32);
    let bar = Some(Bar {
        fill: part(gauge.used),
        tick: part(gauge.request),
        role,
    });
    Metered {
        bar,
        text,
        role,
        said,
    }
}

/// What the container is doing, in its colour.
fn state(one: &Container) -> (String, Role) {
    match &one.state {
        State::Running { .. } if one.ready => ("running".into(), Role::Ok),
        State::Running { .. } => ("running · not ready".into(), Role::Warn),
        State::Waiting { reason } => (format!("waiting · {reason}"), Role::Bad),
        State::Terminated { reason, exit: 0 } => (format!("terminated · {reason}"), Role::Faint),
        State::Terminated { reason, .. } => (format!("terminated · {reason}"), Role::Bad),
        State::Unknown => ("unknown".into(), Role::Faint),
    }
}

/// `Error · exit 1 · 2m`.
fn ended(one: &Container, now: Timestamp) -> Span<'static> {
    let Some(last) = &one.last else {
        return Span::sign("–", Role::Ghost);
    };
    let when = last.at.map(|at| format!(" · {}", age(at, now)));
    let role = match last.exit {
        0 => Role::Muted,
        _ => Role::Bad,
    };
    let said = format!(
        "{} · exit {}{}",
        last.reason,
        last.exit,
        when.unwrap_or_default()
    );
    Span::thin(said, role)
}

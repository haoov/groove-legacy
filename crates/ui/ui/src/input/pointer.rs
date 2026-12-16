//! What a press, a drag and a click do, through what the last frame drew.

mod agent;
mod asking;
mod board;
mod clusters;
mod drag;
mod focus;
mod followed;
mod graphs;
mod halved;
mod lifted;
mod menu;
mod mr;
mod plan;
pub(super) mod proposed;
mod rail;
mod resources;
mod settings;
mod shell;
mod sidebar;
mod skilled;
mod surface;
mod synced;

pub(super) use agent::read_out;
pub(super) use asking::keyed;
pub(super) use graphs::{applied as graph_applied, pointed as graph_pointed};
pub(crate) use halved::under as half_under;
pub(super) use menu::asked;
pub(super) use sidebar::act_on;
pub(super) use surface::{at, middle};

use groove_controllers::{AppState, Command, delivery, task, workspace};
use groove_types::DiffView;

use self::board::opened_session;
pub(super) use self::board::{toggled as board_toggled, went as board_went};
pub(super) use self::drag::nudged;
use self::drag::{counted, drag_to, grab};
use self::focus::focused;
use self::menu::{chosen, select_worktree};
use self::sidebar::{finding, twisty};
use self::surface::{blamed, closing, defined, extended, in_files, landed, lensed, switch};
use super::selection;
use crate::hit::{Hits, Target};
use crate::views::session::graphs::ChartHit;
use crate::{Held, Ui};
use groove_ui_kit::base::ctx::Metrics;

/// A press on a boundary takes hold of it; anywhere else is a click.
pub(super) fn press(
    x: f32,
    y: f32,
    mods: super::Modifiers,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    ui.clicked = Some(counted(ui.clicked, x, y, metrics));
    ui.session.grids.bypassed = mods.shift;
    halved::keyed(ui, hits, (x, y));
    match hits.at(x, y) {
        Some(Target::Split(edge)) => grab(ui, edge, x, y, metrics),
        Some(Target::PaneRule(at, beside)) => {
            ui.held = Some(crate::Held::PaneRule(at, beside));
            Vec::new()
        }
        Some(Target::ResourceEdge(label)) => resources::held(ui, app, hits, (label, x)),
        Some(Target::BoardEdge(at)) => board::held(ui, hits, (at, x)),
        Some(Target::ResourceCopy(_, Some(opens))) if mods.ctrl => resources::followed(ui, *opens),
        Some(Target::BoardRow(at)) if ui.overlay.is_none() => {
            board::pressed(at, (y, mods.ctrl), ui, app)
        }
        Some(Target::Code) if mods.ctrl => defined(ui, app, hits, metrics, (x, y)),
        Some(Target::Chat) if mods.ctrl => followed::followed(ui, app, hits, (x, y)),
        Some(Target::Plan(crate::views::session::plan::Act::Step(id))) => {
            plan::takes(ui, id, y);
            click(x, y, ui, app, hits, metrics)
        }
        Some(Target::Chart(hit @ (ChartHit::Grab(_) | ChartHit::Size(_)))) => {
            lifted::takes(ui, app, hits, (hit, (x, y)), metrics);
            Vec::new()
        }
        Some(Target::Session(id)) => {
            rail::takes(ui, app, &id, (x, y), metrics);
            click(x, y, ui, app, hits, metrics)
        }
        _ => click(x, y, ui, app, hits, metrics),
    }
}

/// The pointer let go: whatever a drag carried lands.
pub(super) fn dropped(ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let mut out = board::dropped(ui, app);
    out.extend(rail::dropped(ui, app));
    out.extend(plan::dropped(ui, app));
    out.extend(lifted::dropped(ui, app));
    out
}

/// The pointer moved: a boundary follows it, or the open file holds more.
pub(super) fn moved(
    x: f32,
    y: f32,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    match &ui.held {
        Some(Held::Edge(_)) => drag_to(ui, x, y, metrics),
        Some(Held::Task { .. }) => board::carried(y, ui, app, hits, metrics),
        Some(Held::Session { .. }) => rail::carried(y, ui, app, metrics),
        Some(Held::Step { .. }) => plan::carried(y, ui, app, hits, metrics),
        Some(Held::Lens) => lensed(y, ui, app, hits, metrics),
        Some(Held::Thumb(which)) => ui.thumbed(*which, y, hits, metrics.tokens().row),
        Some(Held::Clicking(_) | Held::Selecting(_)) => {
            return selection::carried(ui, app, (x, y), hits, metrics);
        }
        Some(Held::Text) => return extended((x, y), ui, app, hits, metrics),
        Some(Held::Column(_)) => crate::columns::dragged(ui, x, metrics),
        Some(Held::Reading | Held::Prompt) => agent::dragged(ui, hits, (x, y), metrics),
        Some(Held::Chart) => lifted::carried(ui, hits, (x, y), metrics),
        Some(Held::PaneRule(at, beside)) => halved::carried(ui, hits, (*at, *beside), (x, y)),
        None => {
            graphs::pointed(ui, app, hits, (x, y));
        }
    }
    Vec::new()
}

/// What was drawn under the point, acted on.
fn click(
    x: f32,
    y: f32,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    let target = hits.at(x, y);
    if ui.menu().is_some() {
        return chosen(target, ui);
    }
    if ui.asking().is_some() {
        return asking::clicked(target, ui);
    }
    if matches!(ui.overlay, Some(crate::Overlay::Keys(_))) {
        if target != Some(Target::Popup) {
            ui.overlay = None;
        }
        return Vec::new();
    }
    if target == Some(Target::KeysPopup) {
        ui.overlay = Some(crate::Overlay::Keys(String::new()));
        return Vec::new();
    }
    if ui.board.open && ui.overlay.is_none() && !ui.settings.open && !board::inside(&target) {
        ui.board.open = false;
        return Vec::new();
    }
    focused(&target, ui);
    acted(target, (x, y), ui, app, hits, metrics)
}

/// What `target` does when a key stands for its click.
pub(crate) fn pressed(
    target: Target,
    ui: &mut Ui,
    app: &AppState,
    (hits, metrics): (&Hits, Metrics),
) -> Vec<Command> {
    acted(Some(target), (0.0, 0.0), ui, app, hits, metrics)
}

/// What one target does when it is clicked.
fn acted(
    target: Option<Target>,
    point: (f32, f32),
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    if let Some(commands) = elsewhere(target.as_ref(), point, ui, app, hits, metrics) {
        return commands;
    }
    match target {
        Some(Target::Worktree(worktree)) => select_worktree(app, worktree),
        Some(Target::File(path)) => opened(ui, app, path),
        Some(Target::Layout(view)) => viewing(ui, app, view, (hits, metrics)),
        Some(Target::WorktreeOpened(worktree)) => menu::opened_worktree(ui, app, worktree),
        Some(Target::Against(mode)) => one(workspace::Command::SetMode { mode }),
        Some(Target::Code) => selecting(point, ui, app, hits, metrics),
        Some(Target::Read(path)) => one(workspace::Command::MarkRead { path }),
        Some(Target::Note(origin, button)) => surface::noted(ui, app, origin, button),
        Some(Target::Compose(asked)) => surface::composing(ui, asked),
        Some(Target::Gap { row, way }) => one(workspace::Command::OpenGap { row, way }),
        Some(Target::Finding) => finding(ui),
        Some(Target::Map) => mapping(point.1, ui, app, hits, metrics),
        Some(Target::Thumb(which)) => {
            ui.held = Some(Held::Thumb(which));
            ui.thumbed(which, point.1, hits, metrics.tokens().row);
            Vec::new()
        }
        Some(Target::Commit(sha) | Target::Blamed(sha)) => blamed(ui, sha),
        Some(Target::MrAct(act)) => mr::acted(ui, app, act),
        Some(Target::Working) => one(workspace::Command::LeaveCommit),
        Some(target @ (Target::Dir(_) | Target::Group(_))) => twisty(ui, target),
        one => tasked(one, ui, app),
    }
}

/// What the task and its MR are asked from the pages that show them.
fn tasked(target: Option<Target>, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    match target {
        Some(Target::MrPage(url)) => vec![Command::Delivery(delivery::Command::BrowseMr { url })],
        Some(Target::TaskPage(url) | Target::Link(url)) => one_task(task::Command::Browse { url }),
        Some(Target::Chart(hit)) => graphs::clicked(hit, ui, app),
        Some(one @ (Target::ChartThis(..) | Target::ContainerUsage(..))) => {
            graphs::this(one, ui, app)
        }
        one => answered(one, ui, app),
    }
}

/// A tab opened or closed, or a block folded.
fn answered(target: Option<Target>, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    match target {
        Some(Target::OpenTab(path)) => in_files(ui, app, path),
        Some(Target::CloseTab(path)) => closing(ui, app, path),
        Some(Target::Block(line)) => surface::fold(ui, app, line),
        _ => Vec::new(),
    }
}

fn one(command: workspace::Command) -> Vec<Command> {
    vec![Command::Workspace(command)]
}

fn one_task(command: task::Command) -> Vec<Command> {
    vec![Command::Task(command)]
}

/// In the Diff, the file focused; anything else, the file in the Files mode.
fn opened(ui: &mut Ui, app: &AppState, path: String) -> Vec<Command> {
    use crate::views::session::files::moded::{diffing, drifting};
    if diffing(ui) || drifting(app, ui) {
        return sidebar::shown(ui, path);
    }
    in_files(ui, app, path)
}

fn viewing(ui: &mut Ui, app: &AppState, view: DiffView, at: (&Hits, Metrics)) -> Vec<Command> {
    switch(ui, app, view, at);
    Vec::new()
}

/// A press in the rows lands the caret and starts a selection.
fn selecting(
    point: (f32, f32),
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    ui.held = Some(Held::Text);
    landed(ui, app, hits, metrics, point)
}

/// A press on the change column takes hold of the lens.
fn mapping(y: f32, ui: &mut Ui, app: &AppState, hits: &Hits, metrics: Metrics) -> Vec<Command> {
    ui.held = Some(Held::Lens);
    lensed(y, ui, app, hits, metrics);
    Vec::new()
}

/// What another surface answers for: the board's own rows, or the rail's.
fn elsewhere(
    target: Option<&Target>,
    point: (f32, f32),
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Option<Vec<Command>> {
    let target = target?;
    board::acted(target, ui)
        .or_else(|| plan::acted(target, ui, app))
        .or_else(|| rail::acted(target, ui))
        .or_else(|| agent::reviewed(target))
        .or_else(|| agent::acted(target, point, ui, app, hits, metrics))
        .or_else(|| shell::acted(target, point, ui, app, (hits, metrics)))
        .or_else(|| proposed::acted(target, ui, app, metrics))
        .or_else(|| settings::acted(target, ui, app, hits))
        .or_else(|| resources::acted(target, ui, app, hits))
}

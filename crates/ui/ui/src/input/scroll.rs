//! Where the wheel leaves each column that scrolls.

use groove_controllers::{AppState, Command};

use super::Delta;
use crate::Ui;
use crate::hit::{Hits, Scroller, Target};
use crate::layout::Layout;
use crate::views::session::View;
use crate::views::session::resources::ObjectView;
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::tokens::Tokens;

/// The column under the pointer scrolls, in whichever half of a split it stands.
pub(super) fn scroll(
    point: (f32, f32),
    delta: Delta,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    let half = super::pointer::half_under(ui, hits, point);
    let Some(mode) = half.filter(|one| *one != ui.session.view) else {
        return routed(point, delta, ui, app, hits, metrics);
    };
    let kept = std::mem::replace(&mut ui.session.view, mode);
    let out = routed(point, delta, ui, app, hits, metrics);
    ui.session.view = kept;
    out
}

/// The column under the pointer scrolls; wheel down is rows up.
fn routed(
    point: (f32, f32),
    delta: Delta,
    ui: &mut Ui,
    app: &AppState,
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    let (x, y) = point;
    let layout = Layout::of(metrics, ui);
    let tokens = metrics.tokens();
    let pixels = |height: f32| delta.down(height);
    if overlaid(ui, delta, point, (hits, metrics)) {
        return Vec::new();
    }
    if let Some(cards) = carded(ui, &layout, point) {
        ui.wheeled(cards, pixels(tokens.row), hits);
        return Vec::new();
    }
    if middled(ui) && layout.agent.contains(x, y) {
        in_tab(ui, hits, delta, &tokens);
        return Vec::new();
    }
    // The agent or the board first: with the rail folded, they run across the rail's column.
    if layout.agent.contains(x, y) {
        agent(ui, delta, point, (hits, metrics));
        return Vec::new();
    }
    if x <= layout.rail.right() {
        in_rail(pixels(tokens.line), pixels(tokens.row), ui, hits);
        return Vec::new();
    }
    if layout.manual.contains(x, y) {
        return shelled(ui, app, delta, point, hits, metrics);
    }
    if !layout.sidebar.is_empty() && x >= layout.sidebar.x {
        ui.wheeled(beside(app, ui), pixels(tokens.row), hits);
        return Vec::new();
    }
    in_tab(ui, hits, delta, &tokens);
    Vec::new()
}

/// The wheel over the settings, the floating prompt or another overlay; whether one took it.
fn overlaid(
    ui: &mut Ui,
    delta: Delta,
    point: (f32, f32),
    (hits, metrics): (&Hits, Metrics),
) -> bool {
    if ui.settings.open {
        ui.wheeled(Scroller::Settings, delta.down(metrics.tokens().row), hits);
        return true;
    }
    if ui.prompting() && hits.at(point.0, point.1) == Some(Target::Prompt) {
        agent(ui, delta, point, (hits, metrics));
        return true;
    }
    if ui.board.open && ui.overlay.is_none() {
        ui.wheeled(Scroller::Board, delta.down(metrics.tokens().row), hits);
        return true;
    }
    ui.overlay.is_some()
}

/// The column of cards the wheel stands over: the Overview's, the MR's or the charts.
fn carded(ui: &Ui, layout: &Layout, (x, y): (f32, f32)) -> Option<Scroller> {
    let cards = match ui.session.view {
        View::Overview => Scroller::Overview,
        View::Forge => Scroller::Mr,
        View::Graphs => Scroller::Graphs,
        _ => return None,
    };
    layout.agent.contains(x, y).then_some(cards)
}

/// The middle's own column: the cluster's list, or the code.
fn in_tab(ui: &mut Ui, hits: &Hits, delta: Delta, tokens: &Tokens) {
    let pixels = |height: f32| delta.down(height);
    let listed = ui.session.face() != crate::views::session::Face::File;
    match ui.session.view {
        View::Kubernetes(_) if listed => ui.wheeled(Scroller::Resources, pixels(tokens.line), hits),
        _ => coded(ui, hits, (pixels(tokens.line), delta.across(tokens.line))),
    }
}

/// Whether the middle is a column of its own: the code, or the cluster's.
fn middled(ui: &Ui) -> bool {
    use crate::views::session::files::moded::{coding, kubing};
    coding(ui) || kubing(ui)
}

/// What the sidebar holds: the kinds on the Kubernetes tab, else the files.
fn beside(app: &AppState, ui: &Ui) -> Scroller {
    match middled(ui) {
        true => crate::views::session::files::moded::listed_by(app, ui),
        false => Scroller::Aside,
    }
}

/// The wheel over the code surface, both ways; logs pause above their end and follow at it.
fn coded(ui: &mut Ui, hits: &Hits, (down, across): (f32, f32)) {
    let surface = ui.session.surface();
    let bottom = hits.extent(Scroller::Code(surface));
    let logs = followed(ui);
    if logs == Some(true) {
        *ui.session.scroll_mut() = bottom;
    }
    ui.wheeled(Scroller::Code(surface), down, hits);
    ui.wheeled(Scroller::Across(surface), across, hits);
    if logs.is_some() && ui.session.scroll() >= bottom {
        follow(ui);
    }
}

/// Whether the logs shown follow their last line; none where no logs show.
fn followed(ui: &Ui) -> Option<bool> {
    let tab = ui
        .session
        .resources
        .tab()
        .filter(|_| ui.session.view.kube())?;
    let view = ui.session.object_view().unwrap_or(tab.view);
    (view == ObjectView::Logs).then_some(tab.logs.following)
}

/// The logs shown follow their last line again.
fn follow(ui: &mut Ui) {
    if let Some(tab) = ui.session.resources.tab_mut() {
        tab.logs.following = true;
    }
}

/// The wheel over the agent's pane: the prompt's rows under the pointer, else the conversation.
fn agent(ui: &mut Ui, delta: Delta, point: (f32, f32), (hits, metrics): (&Hits, Metrics)) {
    let tokens = metrics.tokens();
    match hits.at(point.0, point.1) {
        Some(Target::Prompt) => {
            ui.agent.line_mut().scroll = hits.typed().scroll;
            return ui.wheeled(Scroller::Prompt, delta.down(tokens.line), hits);
        }
        Some(Target::AskedCommand(id)) => {
            ui.agent.asked = (id.clone(), ui.agent.asked_scroll(&id));
            return ui.wheeled(Scroller::Asked, delta.down(tokens.row), hits);
        }
        _ => {}
    }
    let far = hits.extent(Scroller::Chat);
    ui.agent.place.scroll = (ui.agent.place.scroll + delta.down(tokens.row)).clamp(0.0, far);
}

/// The wheel over the terminal: to a program that reads the mouse, else its rows scroll.
fn shelled(
    ui: &mut Ui,
    app: &AppState,
    delta: Delta,
    point: (f32, f32),
    hits: &Hits,
    metrics: Metrics,
) -> Vec<Command> {
    let (Some(session), Some(Target::Shell(id))) =
        (app.session.selected.clone(), hits.at(point.0, point.1))
    else {
        return Vec::new();
    };
    let terminal = app.shell.terminal(&session, id);
    if !terminal.is_some_and(|one| one.reads_mouse()) {
        let far = hits.extent(Scroller::Terminal);
        let place = &mut ui.session.grids.place;
        place.scroll = (place.scroll + delta.down(metrics.cell.height)).clamp(0.0, far);
        return Vec::new();
    }
    let Some((col, row)) = super::selection::screen_cell(app, id, point, (hits, metrics)) else {
        return Vec::new();
    };
    let lines = turned(ui, delta, metrics.tokens().line);
    if lines == 0 {
        return Vec::new();
    }
    let scroll = groove_controllers::shell::Command::Scroll {
        session,
        id,
        lines,
        col,
        row,
    };
    vec![Command::Shell(scroll)]
}

/// Whole lines the wheel has turned; what is not yet worth a line is carried on.
fn turned(ui: &mut Ui, delta: Delta, line: f32) -> i32 {
    let pixels = match delta {
        Delta::Lines { down, .. } => down * line * groove_ui_kit::base::tokens::NOTCH,
        Delta::Pixels { down, .. } => down,
    };
    let carried = pixels + ui.session.grids.carried;
    let lines = (carried / line) as i32;
    ui.session.grids.carried = carried - lines as f32 * line;
    lines
}

/// The rail's rows, or the feed when its tab is up.
fn in_rail(lines: f32, rows: f32, ui: &mut Ui, hits: &Hits) {
    match ui.rail.feeding {
        true => ui.wheeled(Scroller::Feed, lines, hits),
        false => ui.wheeled(Scroller::Rail, rows, hits),
    }
}

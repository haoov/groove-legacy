//! The one owner of a `Frame`, and what a new window size asks of the agents.

use groove_controllers::{AppState, Command};
use groove_gfx::{Fonts, Frame};
use groove_types::chat::Chat;

use crate::Ui;
use crate::ctx::{Ctx, Drawn};
use crate::hit::Hits;
use crate::layout::Layout;
use crate::views::session::{View, resources};
use crate::views::{board, overlays, rail, session, settings, splitter};
use groove_ui_kit::base::ctx::Metrics;
use groove_ui_kit::base::style::Styles;

/// The whole window as a display list, rebuilt every frame from state.
pub fn view(app: &AppState, ui: &Ui, metrics: Metrics, fonts: &mut Fonts) -> (Frame, Hits) {
    let tokens = metrics.tokens();
    let styles = Styles::new(app.config.theme(), tokens);
    let mut frame = Frame::new(metrics.size, styles.ground());
    let mut hits = Hits::default();
    {
        let drawn = Drawn {
            layout: listed(Layout::of(metrics, ui), app, ui, metrics),
            hits: &mut hits,
            tip: None,
        };
        let theme = app.config.theme();
        let mut ctx = Ctx::new(theme, metrics, drawn, &mut frame, fonts, ui.hover.clone());
        rail::draw(&mut ctx, app, ui);
        session::draw(&mut ctx, app, ui);
        if ui.line_shown() && !ui.board.open && !ui.settings.open {
            overlays::prompt::draw(&mut ctx, app, ui, 1.0);
        }
        splitter::draw(&mut ctx, ui.rail.stowed);
        session::diff::popup::draw(&mut ctx, app, ui);
        session::diff::completion::draw(&mut ctx, app, ui);
        rail::tip(&mut ctx);
        board::draw(&mut ctx, app, ui);
        settings::draw(&mut ctx, app, ui);
        // What opens over the window appears: its layers fade in as it drops into place.
        let open = ui.motion.opening(metrics.tick);
        if open < 1.0 {
            ctx.fading(open);
        }
        if let Some(menu) = ui.menu() {
            overlays::actions::draw(&mut ctx, app, ui, menu);
        }
        if let Some(ask) = ui.asking() {
            overlays::asking::draw(&mut ctx, app, ui, ask);
        }
        if ui.line_shown() && (ui.board.open || ui.settings.open) {
            overlays::prompt::draw(&mut ctx, app, ui, open);
        }
        if let Some(crate::Overlay::Keys(filter)) = &ui.overlay {
            overlays::keys::draw(&mut ctx, app, ui, filter);
        }
    }
    (frame, hits)
}

/// What the frame needs before it draws: the reads it lacks, every terminal fitted to its pane.
pub fn frame_commands(app: &AppState, ui: &Ui, metrics: Metrics) -> Vec<Command> {
    let mut out = walks(app, ui);
    out.extend(shells_fitted(app, ui, metrics));
    out.extend(login_fitted(app, ui, metrics));
    out.extend(schemas(app, ui));
    out.extend(focuses(app, ui));
    out.extend(session::files::moded::keyed(app, ui));
    let up = ui
        .session
        .shows_mode(crate::views::session::Mode::Kubernetes);
    out.extend(resources::wants(
        app,
        up,
        &ui.session.resources,
        metrics.now,
    ));
    out.extend(resources::tab_wants(
        app,
        up,
        &ui.session.resources,
        metrics.now,
    ));
    out.extend(graphed(app, ui, metrics.now));
    out.extend(sought(app, ui));
    out
}

/// The reads the Graphs mode wants while it shows: each chart on each context, when due.
fn graphed(app: &AppState, ui: &Ui, now: groove_types::Timestamp) -> Vec<Command> {
    let up = charting(ui);
    let session = app.session.selected.as_ref().filter(|_| up);
    let wanted = session.map(|one| groove_controllers::chart::wanted(app, one, now));
    wanted.into_iter().flatten().map(Command::Chart).collect()
}

/// Settings › Clusters looks once for each context's metrics services.
fn sought(app: &AppState, ui: &Ui) -> Vec<Command> {
    let shown =
        ui.settings.open && ui.settings.form.section == crate::views::settings::Section::Clusters;
    let graphs = &app.cluster.store.graphs;
    let unsought = |one: &&groove_types::ClusterConfig| {
        graphs.sought(&one.context).is_none() && !graphs.seeking(&one.context)
    };
    let added = app
        .config
        .clusters()
        .iter()
        .filter(|_| shown)
        .filter(unsought);
    let ask = |one: &groove_types::ClusterConfig| groove_controllers::chart::Command::Services {
        context: one.context.clone(),
    };
    added.map(|one| Command::Chart(ask(one))).collect()
}

/// When the Resources or the charts next change on their own: a time cell turns, a read is due.
pub fn ages_due(app: &AppState, ui: &Ui) -> Option<groove_types::Timestamp> {
    let session = app.session.selected.as_ref();
    let charts = session
        .filter(|_| charting(ui))
        .and_then(|one| groove_controllers::chart::due(app, one));
    let up = ui
        .session
        .shows_mode(crate::views::session::Mode::Kubernetes);
    let resources = up
        .then(|| resources::tab_due(app, &ui.session.resources))
        .flatten();
    [charts, resources].into_iter().flatten().min()
}

/// Whether the object's tab shown holds an Application syncing, whose mark turns.
pub fn spins(app: &AppState, ui: &Ui) -> bool {
    let chat = app
        .session
        .selected
        .as_ref()
        .and_then(|one| app.agent.chat(one));
    if chat.is_some_and(Chat::sending) {
        return true;
    }
    let up = ui
        .session
        .shows_mode(crate::views::session::Mode::Kubernetes);
    let read = ui
        .session
        .resources
        .tab()
        .and_then(|one| one.link.read(app));
    let operation = read.and_then(|one| one.app.as_ref()?.operation.as_ref());
    up && operation.is_some_and(|one| one.running())
}

/// Whether signals fire across the lattice: a defense theme, on the session whose agent works.
pub fn fires(app: &AppState) -> bool {
    let working = app.session.selected().is_some_and(|open| {
        let activity = app.agent.activity(&open.session.id);
        activity.is_some_and(|one| one.class(false) == groove_types::AttentionClass::Moving)
    });
    app.config.theme().defense() && working
}

/// Each source's properties, read once while Providers shows its mapping.
fn schemas(app: &AppState, ui: &Ui) -> Vec<Command> {
    let shown = ui.settings.form.section == settings::Section::Providers
        || !ui.settings.form.search.is_empty();
    if !ui.settings.open || !shown {
        return Vec::new();
    }
    let on = groove_controllers::task_service::source_ids(app.config.config.as_ref());
    let unread = |one: &groove_types::ProviderId| {
        app.config.schema(*one).is_none() && !app.config.reading.contains(one)
    };
    let read = |one| Command::Config(groove_controllers::config::Command::ReadSchema(one));
    on.into_iter().filter(unread).map(read).collect()
}

/// The sign-in's grid to Setup's pane, while Settings shows it.
fn login_fitted(app: &AppState, ui: &Ui, metrics: Metrics) -> Option<Command> {
    let terminal = app.config.login.as_ref().filter(|_| ui.settings.open)?;
    let tokens = metrics.tokens();
    let pane = settings::login_pane(metrics.size.rect(), &tokens);
    let (cols, rows) = crate::layout::grid_in(pane, &tokens, metrics.cell);
    let resize = groove_controllers::config::Command::ResizeLogin { cols, rows };
    (terminal.size() != (cols, rows)).then_some(Command::Config(resize))
}

/// The walk the explorer needs before it can draw a tree.
/// The rows of the worktree's change the frame drew; none while no pane draws it.
pub fn drew_change(app: &AppState, ui: &Ui, hits: &Hits) -> Option<std::ops::Range<usize>> {
    let worktree = groove_controllers::workspace::Slot::Worktree;
    let diff = |one: &View| *one == View::Diff && ui.session.slot_of(*one, app) == worktree;
    let drawn = ui.session.shown().iter().any(diff);
    drawn.then(|| hits.shown(session::Surface::Diff))
}

/// The focus each change a pane shows needs.
fn focuses(app: &AppState, ui: &Ui) -> Vec<Command> {
    let mut slots: Vec<_> = ui
        .session
        .shown()
        .into_iter()
        .map(|one| ui.session.slot_of(one, app))
        .collect();
    slots.dedup();
    let focus = |slot| session::files::moded::focused(app, ui, slot);
    slots.into_iter().filter_map(focus).collect()
}

fn walks(app: &AppState, ui: &Ui) -> Vec<Command> {
    match crate::views::session::files::needs_walk(app, ui) {
        true => vec![Command::Workspace(
            groove_controllers::workspace::Command::ListPaths,
        )],
        false => Vec::new(),
    }
}

/// The session's terminal to the grid its pane now holds.
fn shells_fitted(app: &AppState, ui: &Ui, metrics: Metrics) -> Vec<Command> {
    let Some(session) = app.session.selected.clone() else {
        return Vec::new();
    };
    let Some(shell) = app.shell.shell(&session) else {
        return Vec::new();
    };
    let (tokens, layout) = (metrics.tokens(), Layout::full(metrics, ui));
    let (cols, rows) = crate::layout::grid_in(layout.shell_pane(&tokens), &tokens, metrics.cell);
    let Some(terminal) = shell.terminal.as_ref() else {
        return Vec::new();
    };
    if terminal.size() == (cols, rows) {
        return Vec::new();
    }
    let id = shell.id;
    let resize = groove_controllers::shell::Command::Resize {
        session,
        id,
        cols,
        rows,
    };
    vec![Command::Shell(resize)]
}

/// The Graphs mode in sight, no settings or board over it.
fn charting(ui: &Ui) -> bool {
    ui.session.shows(View::Graphs) && !ui.settings.open && !ui.board.open
}

/// The band grown by the rows it lists, the command line grown up into the middle to hold it.
fn listed(mut layout: Layout, app: &AppState, ui: &Ui, metrics: Metrics) -> Layout {
    if layout.band <= 0.0 {
        return layout;
    }
    let (tokens, row) = (metrics.tokens(), metrics.cell.height);
    let band = layout.band + overlays::prompt::listed(app, ui, (row, tokens.xs));
    let grow = (band + tokens.bar - layout.manual.h).clamp(0.0, layout.agent.h);
    (layout.manual.y, layout.manual.h) = (layout.manual.y - grow, layout.manual.h + grow);
    layout.agent.h -= grow;
    layout.band = band.min((layout.manual.h - tokens.bar).max(0.0));
    layout
}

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
            layout: Layout::of(metrics, ui),
            hits: &mut hits,
            cushion: 0.0,
            tip: None,
        };
        let theme = app.config.theme();
        let mut ctx = Ctx::new(theme, metrics, drawn, &mut frame, fonts, ui.hover.clone());
        if ui.settings.open {
            settings::draw(&mut ctx, app, ui);
        } else {
            rail::draw(&mut ctx, app, ui);
            session::draw(&mut ctx, app, ui);
            splitter::draw(&mut ctx, ui.rail.stowed);
            session::diff::popup::draw(&mut ctx, app, ui);
            session::diff::completion::draw(&mut ctx, app, ui);
            rail::tip(&mut ctx);
            board::draw(&mut ctx, app, ui);
        }
        // What opens over the window appears: its layers fade in as it drops into place.
        let open = ui.motion.opening(metrics.tick);
        if open < 1.0 {
            ctx.fading(open);
        }
        if let Some(menu) = ui.menu() {
            overlays::actions::draw(&mut ctx, menu);
        }
        if let Some(ask) = ui.asking() {
            overlays::asking::draw(&mut ctx, app, ask);
        }
        if let Some(palette) = ui.palette() {
            overlays::palette::draw(&mut ctx, app, (palette, open));
        }
        if let Some(crate::Overlay::Finder(finder)) = &ui.overlay {
            overlays::finder::draw(&mut ctx, app, ui, finder);
        }
        if ui.prompting() {
            overlays::prompt::draw(&mut ctx, app, ui, open);
        }
    }
    (frame, hits)
}

/// What the frame needs before it draws: the reads it lacks, every terminal fitted to its pane.
pub fn frame_commands(app: &AppState, ui: &Ui, metrics: Metrics) -> Vec<Command> {
    let mut out = walks(app, ui);
    out.extend(shells_fitted(app, ui, metrics));
    out.extend(bound_fitted(app, ui, metrics));
    out.extend(login_fitted(app, ui, metrics));
    out.extend(schemas(app, ui));
    out.extend(session::files::moded::focused(app, ui));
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
    let listed = up && ui.session.resources.tab().is_none();
    if app
        .cluster
        .store
        .due()
        .is_some_and(|due| due <= metrics.now)
        && listed
    {
        let age = groove_controllers::cluster::Command::Age { now: metrics.now };
        out.push(Command::Cluster(age));
    }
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
        ui.settings.open && ui.settings.section == crate::views::settings::Section::Clusters;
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
    let held = &ui.session.resources;
    let listed = held.tab().is_none().then(|| app.cluster.store.due());
    let due = [listed.flatten(), resources::tab_due(app, held)];
    let resources = up.then(|| due.into_iter().flatten().min()).flatten();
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
    let shown =
        ui.settings.section == settings::Section::Providers || !ui.settings.search.is_empty();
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
fn walks(app: &AppState, ui: &Ui) -> Vec<Command> {
    match crate::views::session::files::needs_walk(app, ui) {
        true => vec![Command::Workspace(
            groove_controllers::workspace::Command::ListPaths,
        )],
        false => Vec::new(),
    }
}

/// The open section's terminals, each to the grid its pane now holds.
fn shells_fitted(app: &AppState, ui: &Ui, metrics: Metrics) -> Vec<Command> {
    let Some(session) = app.session.selected.clone().filter(|_| ui.session.manual) else {
        return Vec::new();
    };
    let Some(shells) = app.shell.shells(&session) else {
        return Vec::new();
    };
    let (tokens, layout) = (metrics.tokens(), Layout::of(metrics, ui));
    let shown = shells.shown();
    let panes = layout.shell_panes(&tokens, shown.len());
    shown
        .iter()
        .zip(panes)
        .filter_map(|(shell, pane)| {
            let (cols, rows) = crate::layout::grid_in(pane, &tokens, metrics.cell);
            let terminal = shell.terminal.as_ref()?;
            (terminal.size() != (cols, rows)).then(|| {
                let (session, id) = (session.clone(), shell.id);
                Command::Shell(groove_controllers::shell::Command::Resize {
                    session,
                    id,
                    cols,
                    rows,
                })
            })
        })
        .collect()
}

/// The rows a running command's block shows of Groove's bash.
const LIVE_ROWS: u16 = 16;

/// Groove's bash, as wide as the conversation's blocks.
fn bound_fitted(app: &AppState, ui: &Ui, metrics: Metrics) -> Option<Command> {
    let session = app.session.selected.clone()?;
    let bound = app.shell.bound(&session)?;
    let terminal = bound.shell.terminal.as_ref()?;
    let (tokens, layout) = (metrics.tokens(), Layout::of(metrics, ui));
    let wide = layout.agent.w - (tokens.xl + tokens.md) * 2.0;
    let cols = (wide / metrics.cell.width).floor().max(1.0) as u16;
    let id = bound.id;
    let resize = groove_controllers::shell::Command::Resize {
        session,
        id,
        cols,
        rows: LIVE_ROWS,
    };
    (terminal.size() != (cols, LIVE_ROWS)).then_some(Command::Shell(resize))
}

/// The Graphs mode in sight, no settings or board over it.
fn charting(ui: &Ui) -> bool {
    ui.session.shows(View::Graphs) && !ui.settings.open && !ui.board.open
}

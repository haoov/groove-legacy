mod agent;
mod appearance;
mod asks;
mod attaching;
mod board;
mod budget;
mod chat;
mod chords;
mod clusters;
mod colon_line;
mod command_line;
mod completion;
mod definition;
mod diagnostics;
mod diff;
mod diff_budget;
mod editing;
mod feed;
mod field;
mod file_budget;
mod files;
mod finder_picks;
mod finder_sources;
mod finding;
mod first_run;
mod focus;
mod focus_line;
mod frame;
mod grounds;
mod hover;
mod keymap;
mod keymode;
mod leader;
mod manual;
mod mapping;
mod menu_rows;
mod modes;
mod motion;
mod mouse;
mod overview;
mod panels;
mod pasting;
mod pending;
mod perf;
mod perf_chat;
mod perf_editor;
mod perf_moves;
mod perf_servers;
mod perf_slash;
mod rail;
mod rail_drag;
mod rail_fold;
mod rail_keys;
mod regions;
mod resources;
mod reviews;
mod scoping;
mod settings;
mod slash;
mod structure;
mod terminal;

use groove_controllers::session_service::Open;
use groove_controllers::{AppState, Command};
use groove_gfx::{Rect, Size};
use groove_types::{
    FileDiff, FileStatus, PoolEntry, Repo, RepoId, Session, SessionId, SessionState, Timestamp,
    Worktree, WorktreeId,
};

use crate::hit::Hits;
use crate::input::{Input, Key, Modifiers, handle};
use crate::{Metrics, Ui};

/// The window every mouse test works in.
const WINDOW: (u32, u32) = (1280, 800);

/// Groove's own ring, and its shifted half.
const ALT: Modifiers = Modifiers {
    ctrl: false,
    shift: false,
    alt: true,
};
const ALT_SHIFT: Modifiers = Modifiers {
    ctrl: false,
    shift: true,
    alt: true,
};
const CTRL_SHIFT: Modifiers = Modifiers {
    ctrl: true,
    shift: true,
    alt: false,
};

/// A key, with nothing drawn: a key never reads the regions.
fn press(key: Key, mods: Modifiers, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let input = Input::Key { key, mods };
    handle(input, ui, app, &Hits::default(), window())
}

/// Each character of `text` as a key; what the last one asked.
fn typed(text: &str, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let mut last = Vec::new();
    for c in text.chars() {
        last = press(Key::Char(c), Modifiers::default(), ui, app);
    }
    last
}

/// A click in the middle of what was drawn there.
fn click(rect: Rect, ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    let input = Input::Press {
        x: rect.x + rect.w / 2.0,
        y: rect.y + rect.h / 2.0,
        mods: Default::default(),
    };
    handle(input, ui, app, hits, window())
}

/// The pointer at a physical x, mid-drag.
fn drag(x: f32, ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    handle(Input::Move { x, y: 0.0 }, ui, app, hits, window())
}

/// The pointer at a point, mid-drag.
fn drag_at(x: f32, y: f32, ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    handle(Input::Move { x, y }, ui, app, hits, window())
}

/// A press at a point.
fn pressed(x: f32, y: f32, ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    handle(
        Input::Press {
            x,
            y,
            mods: Default::default(),
        },
        ui,
        app,
        hits,
        window(),
    )
}

fn release(ui: &mut Ui, app: &AppState, hits: &Hits) -> Vec<Command> {
    handle(Input::Release, ui, app, hits, window())
}

/// What the bottom layer of a frame says, in draw order.
fn texts_of(frame: &groove_gfx::Frame) -> Vec<String> {
    frame.layers()[0]
        .texts
        .iter()
        .map(|run| run.text.clone())
        .collect()
}

/// The raised panes a frame drew, each with its layer: rounded quads in the pane's tint.
fn panes(frame: &groove_gfx::Frame, app: &AppState) -> Vec<(usize, Rect)> {
    let tokens = groove_ui_kit::base::tokens::Tokens::new(1.0);
    let tint = groove_ui_kit::base::style::Styles::new(app.config.theme(), tokens).pane();
    let layers = frame.layers().iter().enumerate();
    let quads = layers.flat_map(|(at, one)| one.quads.iter().map(move |quad| (at, quad)));
    quads
        .filter(|(_, quad)| {
            quad.color == tint && quad.shape.radius > 0.0 && quad.shape.stroke == 0.0
        })
        .map(|(at, quad)| (at, quad.rect))
        .collect()
}

/// What every layer of a frame says, bottom layer first.
fn all_texts(frame: &groove_gfx::Frame) -> Vec<String> {
    frame
        .layers()
        .iter()
        .flat_map(|layer| layer.texts.iter().map(|run| run.text.clone()))
        .collect()
}

/// One frame drawn: what every layer of it says, and its hits.
fn render(app: &AppState, ui: &Ui, metrics: Metrics) -> (Vec<String>, Hits) {
    let (frame, hits) = crate::view(app, ui, metrics, &mut groove_gfx::Fonts::embedded());
    (all_texts(&frame), hits)
}

/// The frame's texts, a line drawn in lit pieces read back whole.
fn whole_texts(runs: &[groove_gfx::TextRun]) -> Vec<String> {
    let mut out: Vec<(String, f32, groove_gfx::Rect)> = Vec::new();
    for run in runs {
        match out.last_mut() {
            Some((text, y, clip)) if *y == run.y && *clip == run.clip => text.push_str(&run.text),
            _ => out.push((run.text.clone(), run.y, run.clip)),
        }
    }
    out.into_iter().map(|(text, ..)| text).collect()
}

/// The open file, and the change it belongs to, focused on it.
fn shows(app: &mut AppState, path: &str, before: &str, after: &str) {
    use groove_controllers::workspace_service::from_text;
    open_file(app, from_text(path, before, after));
    changed_files(app, &[(path, before, after)]);
}

/// Several changed files, as one change with nothing open, the first one focused.
fn changed_files(app: &mut AppState, files: &[(&str, &str, &str)]) {
    use groove_controllers::workspace_service::{Changes, aligned};
    let read = files
        .iter()
        .map(|(path, before, after)| aligned(path, before, after))
        .collect();
    app.workspace.own.changes = Changes::new(read);
    let first = files.first().map(|(path, ..)| path.to_string());
    app.workspace.own.changes.focus(first);
    app.workspace.own.files = files
        .iter()
        .map(|(path, _, _)| FileDiff {
            path: (*path).to_string(),
            added: 1,
            deleted: 1,
            status: FileStatus::Modified,
            staged: Some(false),
        })
        .collect();
}

/// The Diff's sidebar with the keyboard, for its own clicks.
fn sidebar_ui() -> Ui {
    let mut ui = Ui::default();
    ui.session.view = crate::views::session::View::Diff;
    ui.focus = crate::Focus::Sidebar;
    ui.split.sidebar = WIDE_SIDEBAR;
    ui
}

/// A sidebar wide enough for its tabs' names whole.
const WIDE_SIDEBAR: f32 = 360.0;

/// One frame drawn in the window: its bottom layer's texts, and its hits.
fn drawn(app: &AppState, ui: &Ui) -> (Vec<String>, Hits) {
    render(app, ui, window())
}

/// The targets one frame in the window drew.
fn drawn_hits(app: &AppState, ui: &Ui) -> Hits {
    drawn(app, ui).1
}

/// The key a test writes as `c`: `\n` enter, `\t` Tab, `⇤` shift+Tab, else the letter.
pub(crate) fn typed_key(c: char) -> Input {
    let (key, shift) = match c {
        '\n' => (Key::Enter, false),
        '\t' => (Key::Tab, false),
        '⇤' => (Key::Tab, true),
        c => (Key::Char(c), false),
    };
    let mods = Modifiers {
        shift,
        ..Modifiers::default()
    };
    Input::Key { key, mods }
}

/// The words of the row pane `P` holds, laid as the last frame laid it.
pub(crate) fn held_words<P: crate::grid::Pane>(app: &AppState, ui: &Ui) -> String {
    let hits = drawn_hits(app, ui);
    let grid = P::grid(app, ui, P::laid(&hits).cols).expect("a grid");
    let at = grid.find(P::held(app, ui).expect("a row held"));
    let row = grid
        .line(at.expect("the row held stands"))
        .expect("its row")
        .0;
    row.text(groove_types::Timestamp::now())
}

/// A click in the middle of a target a fresh frame draws.
fn hit(target: &crate::hit::Target, ui: &mut Ui, app: &AppState) -> Vec<Command> {
    let hits = drawn_hits(app, ui);
    let rect = hits
        .rect_of(target)
        .unwrap_or_else(|| panic!("{target:?} was drawn"));
    click(rect, ui, app, &hits)
}

/// The middle's keyboard on the Files mode.
fn on_file() -> Ui {
    let mut ui = Ui {
        focus: crate::Focus::Middle,
        ..Ui::default()
    };
    ui.session.view = crate::views::session::View::Files;
    ui
}

pub(crate) fn window() -> Metrics {
    metrics(WINDOW.0, WINDOW.1, 1.0)
}

pub(crate) fn metrics(w: u32, h: u32, scale: f32) -> Metrics {
    let design = crate::Tokens::new(1.0);
    Metrics {
        size: Size::new(w, h),
        scale,
        text: design.text,
        cell: Metrics::cell(&mut groove_gfx::Fonts::embedded(), scale, design.text),
        tick: 0,
        now: Timestamp::new(0),
    }
}

fn open(id: &str, title: &str) -> Open {
    Open {
        session: Session {
            id: SessionId::new(id),
            title: title.into(),
            task: None,
            created_at: Timestamp::new(0),
        },
        state: SessionState::default(),
        repos: vec![],
        worktrees: Default::default(),
        status: Default::default(),
        read: Default::default(),
        clusters: vec![],
        pins: vec![],
        plan: Default::default(),
        resuming: false,
        drafts: Default::default(),
    }
}

fn app() -> AppState {
    let mut app = AppState::default();
    app.session.open.push(open("a", "Alpha").into());
    app.session.open.push(open("b", "Beta").into());
    app.session.selected = Some(SessionId::new("a"));
    app.session.pool = vec![PoolEntry {
        slug: "gitlab.example.com/g/kiwi".into(),
        path: "/pool/kiwi".into(),
    }];
    app
}

fn with_repo(mut app: AppState) -> AppState {
    let repo = Repo {
        id: RepoId::new("gitlab.example.com/g/kiwi"),
        host: "gitlab.example.com".into(),
        group_path: "g".into(),
        project: "kiwi".into(),
        local_path: "/pool/kiwi".into(),
    };
    let wt = Worktree {
        id: WorktreeId::new("wt-1"),
        session: SessionId::new("a"),
        repo: repo.id.clone(),
        branch: "explorer/alpha".into(),
        path: "/code/worktrees/a/kiwi/explorer/alpha".into(),
        base_ref: None,
        created_at: Timestamp::new(0),
    };
    app.session
        .branches
        .push((repo.id.clone(), vec!["main".into(), "release/1.0".into()]));
    app.session
        .get_mut(&SessionId::new("a"))
        .unwrap()
        .add_worktree(repo, wt.clone());
    app.session.living = app
        .session
        .open
        .iter()
        .map(|open| groove_controllers::session_service::Living {
            session: open.session.clone(),
            worktrees: open.worktrees.to_vec(),
            repos: open.repos.len(),
            opened: open.session.created_at,
        })
        .collect::<Vec<_>>()
        .into();
    app
}

fn full_app() -> AppState {
    with_repo(app())
}

fn task(short_id: &str, title: &str, external: &str) -> groove_types::Task {
    groove_types::Task {
        external_id: groove_types::ExternalId::new(external),
        short_id: short_id.to_string(),
        title: title.to_string(),
        status: "In progress".into(),
        intent: Some(groove_types::StatusIntent::InProgress),
        priority: Some(groove_types::Priority::High),
        dates: groove_types::TaskDates::default(),
        estimate: Some(4.0),
        logged: Some(1.5),
        synced_at: Timestamp::now(),
        provider: groove_types::ProviderId::Github,
        url: None,
        project: Some("Platform".into()),
        branch_tag: Some("50".into()),
    }
}

/// A file open for editing in the worktree the workspace holds, and active.
fn open_file(app: &mut AppState, file: groove_controllers::workspace_service::Opened) {
    let worktree = match app.workspace.worktree.clone() {
        Some(one) => one,
        None => {
            let one = WorktreeId::new("w");
            app.workspace
                .loaded(one.clone(), Vec::new(), Default::default());
            one
        }
    };
    app.workspace.arrived(&worktree, file, None, true);
}

/// The session surface on the mode and view that draw this face.
fn set_face(ui: &mut Ui, face: crate::views::session::Face) {
    use crate::views::session::{Face, View};
    match face {
        Face::File => ui.session.view = View::Files,
        Face::Stream(view) => {
            ui.session.view = View::Diff;
            ui.session.layout = view;
        }
    }
}

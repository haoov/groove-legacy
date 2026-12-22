mod drag;
mod feed;
mod grid;
mod item;
mod kind;
mod order;

pub use drag::Slot;
pub(crate) use drag::{landing, slot_at, top_of};
pub(crate) use feed::FeedPane;
pub(crate) use feed::tip::{Tip, draw as tip};
pub(crate) use grid::{SessionsPane, let_go};
pub use order::Shut;
pub(crate) use order::shown;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_gfx::{Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::{Counted, Place, Row, Span, drawn};
use crate::hit::Target;
use crate::views::session::status::tinted;
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::grid::{status, tab};
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::widgets::{Pane, ground_under};

/// What the rail remembers between frames.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RailUi {
    /// The panel is folded away.
    pub stowed: bool,
    /// The FEED tab is up, not SESSIONS.
    pub feeding: bool,
    /// Where a carried session would land.
    pub drop: Option<Slot>,
    pub shut: Shut,
    /// The feed's folded run that stands open.
    pub open: Option<RunKey>,
    /// The sessions' scroll, and the heading held while one is; else the selected session is.
    pub sessions: Place,
    pub fed: Place,
    pub(crate) counted: [Counted; 2],
}

/// A folded run of the feed: what kind it folds, and when its newest one happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RunKey {
    pub fold: Fold,
    pub newest: groove_types::Timestamp,
}

/// What a run of the feed folds together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fold {
    Error,
    Note,
    /// A kind of event; a turn's start and end are one.
    Event(groove_types::TimelineKind),
}

/// The rail's panel in its place: the sessions by state, or the feed.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    let layout = ctx.app.layout;
    ground_under(ctx, layout.rail, Ground::Deep);
    groove_ui_kit::widgets::ground_lattice(ctx, layout.rail);
    if !ui.rail.stowed {
        windows(ctx, app, ui);
    }
}

/// The panel on the rail's ground: its rows, then its status line.
pub fn windows(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    let layout = ctx.app.layout;
    let focused = ui.focus == crate::Focus::Rail;
    let mut room = Pane::new().edged(focused).draw(ctx, layout.sessions).room;
    header(ctx, app, ui, &mut room);
    let rows = rows_of(&ctx.tokens, layout.sessions);
    if ui.rail.feeding {
        if let Some(laid) = drawn::<FeedPane>(ctx, app, ui, rows) {
            feed::tipped(ctx, (app, ui), (&laid.0, laid.1, rows));
        }
        return;
    }
    if let Some((grid, _)) = drawn::<SessionsPane>(ctx, app, ui, rows) {
        ctx.clipped(rows, |ctx| drag::lifted(ctx, ui, (&grid, rows)));
    }
}

/// The room the rail's rows stand in, within the sessions' window and inside its frame.
pub(crate) fn rows_of(tokens: &Tokens, sessions: Rect) -> Rect {
    let [rows, _] = column_in(sessions, [Spec::fill(), Spec::default().height(tokens.bar)]);
    rows.pad(Edges::xy(tokens.hairline, tokens.xs))
}

/// The two tabs, how many sessions ask, and the `+` that opens a new explorer; a click
/// elsewhere on it folds the panel to it.
fn header(ctx: &mut Ctx, app: &AppState, ui: &Ui, room: &mut Rect) {
    let mut row = Row::blank();
    row.target = Some(Target::RailFold);
    if ui.focus == crate::Focus::Rail {
        tinted(&mut row, app, ui);
    }
    let sessions = format!("SESSIONS \u{b7} {}", app.session.open.len());
    let feeding = ui.rail.feeding;
    row.spans
        .extend(tab(sessions, (!feeding, Target::RailTab(false))));
    row.spans
        .extend(tab("FEED", (feeding, Target::RailTab(true))));
    let asking = ask_count(app);
    if asking > 0 {
        row.end.extend([
            Span::named(format!("{asking} ASK"), Role::Attention),
            Span::gap(2),
        ]);
    }
    row.end.push(
        Span::icon(Mark::Add, Role::Faint)
            .on(Target::NewExplorer)
            .lit(),
    );
    status(ctx, room, row);
}

/// How many of the rail's sessions ask the user.
fn ask_count(app: &AppState) -> usize {
    let asks =
        |open: &&Open| app.agent.class(&open.session.id) == groove_types::AttentionClass::NeedsYou;
    app.session.opens().filter(asks).count()
}

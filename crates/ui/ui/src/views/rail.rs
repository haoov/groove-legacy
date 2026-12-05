mod drag;
mod feed;
mod item;
mod kind;
mod order;

pub use drag::Slot;
pub(crate) use drag::{landing, slot_at, top_of};
pub(crate) use feed::tip::{Tip, draw as tip};
pub(crate) use item::{asks_to, state_of};
pub use order::Shut;
pub(crate) use order::shown;

use groove_controllers::AppState;
use groove_controllers::session_service::Open;
use groove_types::SessionId;

use self::order::Entry;
use groove_gfx::{Edges, Rect};
use groove_types::Section;

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};
use crate::offsets::listed;
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, Pane, flat_row, ground_under, underlined_tabs};

/// What the rail remembers between frames.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct RailUi {
    /// How far the rows are scrolled, in pixels.
    pub scroll: f32,
    /// How far the feed is scrolled, in pixels.
    pub feed: f32,
    /// The panel is folded to its head.
    pub stowed: bool,
    /// The FEED tab is up, not SESSIONS.
    pub feeding: bool,
    /// The parents folded over their children.
    pub parents: Vec<SessionId>,
    /// Where a carried session would land.
    pub drop: Option<Slot>,
    pub shut: Shut,
    /// The feed's folded run that stands open.
    pub open: Option<RunKey>,
}

/// A folded run of the feed: what kind it folds, and when its newest one happened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunKey {
    pub fold: Fold,
    pub newest: groove_types::Timestamp,
}

/// What a run of the feed folds together.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
    if !over(app, ui) {
        windows(ctx, app, ui);
    }
}

/// The panel folded: the session's middle runs across the column, and its head stands over
/// it, drawn after it as the sidebar's is.
pub fn over(app: &AppState, ui: &Ui) -> bool {
    app.session.selected().is_some() && ui.rail.stowed
}

/// The panel on the rail's ground: its head, then the tab that is up.
pub fn windows(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    let layout = ctx.app.layout;
    Pane::new()
        .headed(!ui.rail.stowed)
        .draw(ctx, layout.sessions);
    let [head, rows] = parts_of(&ctx.tokens, layout.sessions);
    header(ctx, app, ui, head);
    if ui.rail.stowed {
        return;
    }
    if ui.rail.feeding {
        return feed::draw(ctx, rows, app, ui);
    }
    let rows = rows_in(&ctx.tokens, rows);
    items(ctx, app, ui, rows);
    ctx.clipped(rows, |ctx| drag::draw(ctx, app, ui, rows));
}

/// The panel cut in its header and its list.
fn parts_of(tokens: &Tokens, sessions: Rect) -> [Rect; 2] {
    column_in(sessions, [Spec::default().height(tokens.bar), Spec::fill()])
}

fn rows_in(tokens: &Tokens, rows: Rect) -> Rect {
    rows.pad(Edges::xy(0.0, tokens.xs))
}

/// The room the rail's list stands in, within the sessions' window.
pub(crate) fn rows_of(tokens: &Tokens, sessions: Rect) -> Rect {
    let [_, rows] = parts_of(tokens, sessions);
    rows_in(tokens, rows)
}

/// The two tabs, how many sessions ask, and the `+` that opens a new explorer; a click
/// elsewhere on it folds the panel to it.
fn header(ctx: &mut Ctx, app: &AppState, ui: &Ui, line: Rect) {
    let (sm, md) = (ctx.tokens.sm, ctx.tokens.md);
    let row = flat_row(ctx, line, Target::RailFold, false);
    let mut room = row.pad(Edges::across(sm, md));
    let plus = Button::icon(Mark::Add, 0, Target::NewExplorer, Role::Faint);
    plus.right(ctx, &mut room, 0.0);
    let asking = ask_count(app);
    if asking > 0 {
        let asks = format!("{asking} ask");
        Label::new(&asks, ctx.styles.tab(Role::Attention)).right(ctx, &mut room, sm);
    }
    let sessions = format!("SESSIONS \u{b7} {}", app.session.open.len());
    let feeding = ui.rail.feeding;
    let tabs = vec![
        (sessions, Target::RailTab(false), !feeding),
        ("FEED".to_string(), Target::RailTab(true), feeding),
    ];
    underlined_tabs(ctx, &mut room, tabs);
}

/// How many of the rail's sessions ask the user.
fn ask_count(app: &AppState) -> usize {
    let asks = |open: &&Open| {
        let activity = app.agent.activity(&open.session.id);
        activity.is_some_and(|one| one.class() == groove_types::AttentionClass::NeedsYou)
    };
    app.session.open.iter().filter(asks).count()
}

/// One item per line of the rail, scrolled and clipped to `area`; the carried one ghosted.
fn items(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let tokens = ctx.tokens;
    let dragging = ui.rail.drop.is_some();
    let items: Vec<_> = order::entries(app, dragging, &ui.rail)
        .into_iter()
        .map(|entry| {
            let tall = drag::height_of(&tokens, &entry);
            (entry, tall)
        })
        .collect();
    let at = (Scroller::Rail, ui.offset(Scroller::Rail));
    let carried = drag::carried(ui).filter(|_| dragging).map(|one| one.0);
    listed(
        ctx,
        area,
        at,
        &items,
        |(_, tall)| *tall,
        |ctx, rect, (entry, _)| {
            let ghost = ghosted(entry, carried);
            if ghost {
                ctx.fading(groove_ui_kit::base::tokens::GHOST);
            }
            line(ctx, app, ui, rect, entry);
            if ghost {
                ctx.fading(1.0);
            }
        },
    );
}

/// Whether `entry` is the carried session, or one of its children.
fn ghosted(entry: &Entry, carried: Option<&SessionId>) -> bool {
    let Some(carried) = carried else {
        return false;
    };
    match entry {
        Entry::Heading(..) => false,
        Entry::Session(open) => &open.session.id == carried,
        Entry::Child { open, .. } => open.state.parent.as_ref() == Some(carried),
    }
}

fn line(ctx: &mut Ctx, app: &AppState, ui: &Ui, rect: Rect, entry: &Entry) {
    match entry {
        Entry::Session(open) => {
            let kids = item::kids_of(app, &ui.rail.parents, open);
            item::draw(ctx, app, rect, (open, kids));
            groove_ui_kit::shape::bottom_rule(ctx, rect, ctx.styles.line());
        }
        Entry::Child { open, .. } => {
            item::draw_child(ctx, app, rect, open);
            groove_ui_kit::shape::bottom_rule(ctx, rect, ctx.styles.line());
        }
        Entry::Heading(section, count) => {
            let named = groove_ui_kit::widgets::Heading::new(label_of(*section))
                .count(*count)
                .fold(!ui.rail.shut.holds(*section))
                .target(Target::SectionFold(*section));
            let room = rect.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
            named.within(ctx, rect, room);
        }
    }
}

fn label_of(section: Section) -> &'static str {
    match section {
        Section::Active => "active",
        Section::Paused => "paused",
    }
}

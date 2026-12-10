//! The MR mode: the selected worktree's merge request on a card, then its activity.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::{Edges, Rect};
use groove_types::Worktree;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, stack};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, Side, Tab, cap, cap_right, tab_group};

use super::cards::{self, card, titled};
use super::overview::task;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};
use crate::views::session::Noting;
use groove_ui_kit::widgets::Origin;

mod act;
mod activity;
pub mod aside;
mod draft;
mod job;
mod pipeline;

pub use act::MrAct;
pub use activity::Shown;

const MR: &str = "mr";
const ACTIVITY: &str = "activity";

/// The selected worktree, while its MR is known.
pub(crate) fn held(app: &AppState) -> Option<&Worktree> {
    let worktree = app.session.selected_worktree()?;
    app.delivery.held(&worktree.id)?.mr.as_ref()?;
    Some(worktree)
}

/// Whether a reply is typed under one of the MR's threads.
pub(crate) fn replying(app: &AppState, ui: &Ui) -> bool {
    let Some(draft) = ui
        .session
        .noting
        .as_ref()
        .filter(|one| one.anchor.is_none())
    else {
        return false;
    };
    if draft.drafted.is_some() {
        return draft_of(app).is_some();
    }
    read(app).is_some_and(|read| read.threads.iter().any(|one| one.id == draft.thread))
}

/// The review the agent drafted on the selected worktree's MR.
pub(crate) fn draft_of(app: &AppState) -> Option<&groove_types::ReviewDraft> {
    let worktree = held(app)?;
    app.session.selected()?.drafts.get(&worktree.id)
}

/// The selected worktree's MR as its forge last read it.
pub(crate) fn read(app: &AppState) -> Option<&Snapshot> {
    app.delivery.held(&held(app)?.id)?.read.as_ref()
}

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let Some(read) = read(app) else {
        return absent(ctx, app, area);
    };
    let wide = cards::room(ctx, area).w;
    let (card, listed) = (cards::shown(ui, MR), cards::shown(ui, ACTIVITY));
    let body = task::body_height(ctx, &read.details.description, wide + ctx.tokens.md * 2.0);
    let all = activity::items(read);
    let waiting = all.iter().filter(|one| activity::open(one)).count();
    let shown = ui.session.activity;
    let items: Vec<_> = all
        .into_iter()
        .filter(|one| activity::kept(one, shown))
        .collect();
    let each = tall_items(ctx, ui, &items, wide - ctx.tokens.md * 2.0);
    let drafted = draft_of(app);
    let noting = ui.session.noting.as_ref();
    let review = draft::stands(app, read).then(|| draft::height(ctx, drafted, noting, wide));
    let [mr, activity] = heights(ctx, (card, body), (listed, &each));
    let tall: Vec<f32> = [Some(mr), review, Some(activity)]
        .into_iter()
        .flatten()
        .collect();
    let reviewed = review.is_some();
    cards::column(
        ctx,
        (ui, area, Scroller::Mr),
        &tall,
        |ctx, at, rect| match (at, reviewed) {
            (0, _) => detailed(ctx, (area, rect), read, card),
            (1, true) => draft::draw(ctx, (area, rect), (drafted, noting)),
            _ => listed_in(
                ctx,
                (area, rect),
                Listing {
                    items: &items,
                    each: &each,
                    noting: ui.session.noting.as_ref(),
                },
                (listed, shown, waiting, read.details.mine),
            ),
        },
    );
}

/// How tall each activity item stands `inner` across.
fn tall_items(ctx: &mut Ctx, ui: &Ui, items: &[activity::Item], inner: f32) -> Vec<f32> {
    let noting = ui.session.noting.as_ref();
    items
        .iter()
        .map(|one| activity::height(ctx, (one, noting), inner))
        .collect()
}

/// The two cards' heights: the MR's with its body while open, the activity's with its items.
fn heights(ctx: &Ctx, (card, body): (bool, f32), (listed, each): (bool, &[f32])) -> [f32; 2] {
    let (bar, row, md) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.md);
    let listing = match (listed, each.is_empty()) {
        (false, _) => 0.0,
        (true, true) => row + md * 2.0,
        (true, false) => each.iter().sum::<f32>() + md * 2.0,
    };
    let mr = match card {
        true => bar + row * 2.0 + body + md * 2.0 + md,
        false => bar + row + md * 2.0,
    };
    [mr, bar + listing]
}

/// The MR on its card: its state and title, then who opened it, its branches, its description.
fn detailed(ctx: &mut Ctx, (area, rect): (Rect, Rect), read: &Snapshot, shown: bool) {
    let details = &read.details;
    let (mut top, mut room) = card(ctx, rect, Origin::Groove, (MR, shown));
    cap_right(ctx, &mut top, details.state.as_str(), Role::Accent);
    cap(ctx, &mut top, &format!("mr · {}", read.number), Role::Faint);
    titled(ctx, &mut room, &details.title);
    if !shown {
        return;
    }
    let [by, room] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    let by = by.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let said = format!(
        "by {} · {} into {}",
        details.author, details.source_branch, details.target_branch
    );
    Label::new(&said, ctx.styles.small(Role::Faint)).draw(ctx, by);
    task::body(ctx, area, room, &details.description);
}

/// What the activity card lists: its items kept, each one's height, the reply being typed.
struct Listing<'a> {
    items: &'a [activity::Item<'a>],
    each: &'a [f32],
    noting: Option<&'a Noting>,
}

/// The activity on its card: FIX on one's own MR while threads wait, its filter's chips, then
/// each item kept, in time order.
fn listed_in(
    ctx: &mut Ctx,
    (area, rect): (Rect, Rect),
    listing: Listing,
    (shown, filter, waiting, mine): (bool, Shown, usize, bool),
) {
    let (mut top, room) = card(ctx, rect, Origin::Forge, (ACTIVITY, shown));
    if mine && waiting > 0 {
        fix(ctx, &mut top, MrAct::FixNotes);
    }
    let threads = match waiting {
        0 => "THREADS".to_string(),
        count => format!("THREADS · {count}"),
    };
    let chips = [
        ("ALL", Shown::All),
        (threads.as_str(), Shown::Threads),
        ("COMMITS", Shown::Commits),
    ];
    let tabs = chips
        .into_iter()
        .map(|(label, one)| Tab::new(label, Target::ActivityShown(one), one == filter))
        .collect();
    tab_group(ctx, &mut top, tabs, (Side::Right, ctx.tokens.sm));
    cap(ctx, &mut top, "activity", Role::Faint);
    if !shown {
        return;
    }
    let room = room.pad(Edges::all(ctx.tokens.md));
    if listing.items.is_empty() {
        let [line, _] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        Label::new("Nothing yet.", ctx.styles.body(Role::Faint)).draw(ctx, line);
    }
    let specs: Vec<Spec> = listing.each.iter().map(|tall| Spec::tall(*tall)).collect();
    let (laid, _) = stack(room, &specs);
    for (one, at) in listing.items.iter().zip(laid) {
        activity::draw(ctx, (at, area), (one, listing.noting));
    }
}

/// `FIX` at the right of `room`, as the PLAN card's UPDATE stands, sending its skill.
pub(crate) fn fix(ctx: &mut Ctx, room: &mut Rect, act: MrAct) {
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    let button = Button::new("FIX", Target::MrAct(act), Role::Accent, tint).edged(edge);
    button.right(ctx, room, ctx.tokens.sm);
}

/// No MR read yet: still on its way, or none on the branch.
fn absent(ctx: &mut Ctx, app: &AppState, area: Rect) {
    if held(app).is_some() {
        let row = [Spec::tall(ctx.tokens.row), Spec::fill()];
        let [line, _] = column_in(cards::room(ctx, area), row);
        Label::new("Reading the MR…", ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
    }
    none_yet(ctx, area);
}

/// No MR on the branch: one line, and the button that asks the agent to open it.
fn none_yet(ctx: &mut Ctx, area: Rect) {
    let (row, md, sm) = (ctx.tokens.row, ctx.tokens.md, ctx.tokens.sm);
    let specs = [
        Spec::tall(row),
        Spec::tall(row + md),
        Spec::tall(sm),
        Spec::fill(),
    ];
    let [line, mut act, _, _] = column_in(cards::room(ctx, area), specs);
    Label::new("No MR on this branch yet.", ctx.styles.body(Role::Faint)).draw(ctx, line);
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    Button::new(
        "ASK THE AGENT TO OPEN IT",
        Target::MrAct(MrAct::Create),
        Role::Accent,
        tint,
    )
    .edged(edge)
    .left(ctx, &mut act, 0.0);
}

/// The open job's log, the Change view that stands while one is open.
pub fn job_pane(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let Some(read) = read(app) else {
        return absent(ctx, app, area);
    };
    let job = app.delivery.job.as_ref();
    match job.is_some_and(|one| job::holds(read, &one.id)) {
        true => job::draw(ctx, (app, ui), read, area),
        false => draw(ctx, app, ui, area),
    }
}

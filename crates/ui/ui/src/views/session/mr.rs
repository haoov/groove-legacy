//! The MR mode: the selected worktree's merge request on a card, then its activity.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::{Edges, Rect};
use groove_types::Worktree;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::from_top;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Side, Tab, cap, cap_right, tab_group};

use super::cards::{self, carded, headed, titled};
use super::overview::task;
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};

mod activity;
pub mod aside;

pub use activity::Shown;

const MR: &str = "mr";
const ACTIVITY: &str = "activity";

/// The selected worktree, while its MR is known.
pub(crate) fn held(app: &AppState) -> Option<&Worktree> {
    let worktree = app.session.selected_worktree()?;
    app.delivery.held(&worktree.id)?.mr.as_ref()?;
    Some(worktree)
}

/// The selected worktree's MR as its forge last read it.
pub(crate) fn read(app: &AppState) -> Option<&Snapshot> {
    app.delivery.held(&held(app)?.id)?.read.as_ref()
}

pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, area: Rect) {
    let Some(read) = read(app) else {
        let line = from_top(&mut cards::room(ctx, area), ctx.tokens.row, 0.0);
        Label::new("Reading the MR…", ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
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
    let inner = wide - ctx.tokens.md * 2.0;
    let each: Vec<f32> = items
        .iter()
        .map(|one| activity::height(ctx, one, inner))
        .collect();
    let (bar, row, md) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.md);
    let listing = match (listed, each.is_empty()) {
        (false, _) => 0.0,
        (true, true) => row + md * 2.0,
        (true, false) => each.iter().sum::<f32>() + md * 2.0,
    };
    let tall = [
        match card {
            true => bar + row * 2.0 + body + md * 2.0 + md,
            false => bar + row + md * 2.0,
        },
        bar + listing,
    ];
    cards::column(
        ctx,
        (ui, area, Scroller::Mr),
        &tall,
        |ctx, at, rect| match at {
            0 => detailed(ctx, (area, rect), read, card),
            _ => listed_in(ctx, (area, rect), (&items, &each), (listed, shown, waiting)),
        },
    );
}

/// The MR on its card: its state and title, then who opened it, its branches, its description.
fn detailed(ctx: &mut Ctx, (area, rect): (Rect, Rect), read: &Snapshot, shown: bool) {
    let details = &read.details;
    let mut room = carded(ctx, rect);
    let mut top = headed(ctx, &mut room, (MR, shown));
    cap_right(ctx, &mut top, details.state.as_str(), Role::Accent);
    cap(ctx, &mut top, &format!("mr · {}", read.number), Role::Faint);
    titled(ctx, &mut room, &details.title);
    if !shown {
        return;
    }
    let by = from_top(&mut room, ctx.tokens.row, 0.0);
    let by = by.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let said = format!(
        "by {} · {} into {}",
        details.author, details.source_branch, details.target_branch
    );
    Label::new(&said, ctx.styles.small(Role::Faint)).draw(ctx, by);
    task::body(ctx, area, room, &details.description);
}

/// The activity on its card: its filter's chips, then each item kept, in time order.
fn listed_in(
    ctx: &mut Ctx,
    (area, rect): (Rect, Rect),
    (items, each): (&[activity::Item], &[f32]),
    (shown, filter, waiting): (bool, Shown, usize),
) {
    let mut room = carded(ctx, rect);
    let mut top = headed(ctx, &mut room, (ACTIVITY, shown));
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
    let mut room = room.pad(Edges::all(ctx.tokens.md));
    if items.is_empty() {
        let line = from_top(&mut room, ctx.tokens.row, 0.0);
        Label::new("Nothing yet.", ctx.styles.body(Role::Faint)).draw(ctx, line);
    }
    for (one, tall) in items.iter().zip(each) {
        let at = from_top(&mut room, *tall, 0.0);
        activity::draw(ctx, (at, area), one);
    }
}

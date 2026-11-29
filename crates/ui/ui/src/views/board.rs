//! The board: a panel of glass over the session, one list at a time as a table.

mod acts;
mod columns;
mod keys;
mod rows;
mod state;

pub use acts::{Offered, menu, went};
pub use columns::label;
pub use rows::{Item, count, items};
pub use state::{BoardUi, Find};

use groove_controllers::AppState;
use groove_gfx::{Align, Edges, Rect};

use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::{Scroller, Target};
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{
    Corner, Material, Rows, Search, Side, Sorted, Tab, Table, focus_ring, panel_at, panel_head,
    tab_group,
};

/// Which list the panel shows.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum List {
    #[default]
    Live,
    Next,
    Review,
}

impl List {
    pub const ALL: [List; 3] = [List::Live, List::Next, List::Review];

    pub fn name(self) -> &'static str {
        match self {
            List::Live => "LIVE",
            List::Next => "UP NEXT",
            List::Review => "REVIEW",
        }
    }

    /// The list beside this one, from the last back to the first.
    pub fn stepped(self, forward: bool) -> List {
        let at = List::ALL.iter().position(|one| *one == self).unwrap_or(0);
        let len = List::ALL.len();
        match forward {
            true => List::ALL[(at + 1) % len],
            false => List::ALL[(at + len - 1) % len],
        }
    }
}

/// The panel centred on the window, a margin around it: its lists as tabs, then the one shown.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    if !ui.board.open {
        return;
    }
    let margin = ctx.tokens.modal_top / 2.0;
    let place = ctx.window.pad(Edges::all(margin));
    let wide = place.w.min(ctx.tokens.board);
    let place = place.align((wide, place.h), Align::Center, Align::Start);
    groove_ui_kit::widgets::dimmed(ctx, Material::Glass);
    let edge = (ctx.styles.border(), Material::Glass);
    let corner = (place.x, place.y);
    let rect = panel_at(ctx, corner, Corner::TopLeft, (place.w, place.h), edge);
    ctx.hit(rect, Target::BoardPanel);
    focus_ring(ctx, rect);
    let head = ctx.tokens.bar + ctx.tokens.xs * 2.0;
    let [head, body] = column_in(rect, [Spec::default().height(head), Spec::fill()]);
    panel_head(ctx, head, false);
    tabs(ctx, app, ui, head);
    let mut column = body.pad(Edges::all(ctx.tokens.sm));
    let items = items(app, ui);
    if let Some(find) = &ui.board.find {
        let search = Search::new(&find.query, Target::BoardFind, find.typing).hint("title");
        let total = count(app, ui.board.list);
        let said = format!("{} of {total}", items.len());
        crate::views::session::diff::finder::row_over(ctx, &mut column, search, Some(&said));
    }
    table(ctx, app, ui, column, &items);
}

/// `LIVE 12`, `UP NEXT 8`, `REVIEW 5`: one tab a list, the one shown held.
fn tabs(ctx: &mut Ctx, app: &AppState, ui: &Ui, head: Rect) {
    let labels: Vec<String> = List::ALL
        .iter()
        .map(|one| format!("{} {}", one.name(), count(app, *one)))
        .collect();
    let tabs = List::ALL
        .iter()
        .zip(&labels)
        .map(|(one, label)| Tab::new(label, Target::BoardList(*one), *one == ui.board.list))
        .collect();
    let mut room = head.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    tab_group(ctx, &mut room, tabs, (Side::Left, 0.0));
}

/// The list's table on the panel's ground, sorted and sized as the Kubernetes list is.
fn table(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect, items: &[Item<'_>]) {
    let board = &ui.board;
    let columns = columns::of(board.list, board.widths.get(&board.list));
    let sorted = board
        .sort()
        .map_or(Sorted::NONE, |(column, descending)| Sorted {
            column,
            descending,
        });
    let table = Table {
        columns: &columns,
        rows: Rows {
            first: ctx.tokens.row,
            under: 0.0,
            ruled: false,
            carded: false,
            gridded: true,
            bare: true,
        },
        count: items.len(),
        offset: board.scroll,
        selected: board.selected,
        sorted: Some(sorted),
        cushion: 0.0,
    };
    let now = ctx.now;
    let laid = table.draw(ctx, body, |at| columns::shown(app, items[at], at, now));
    ctx.app.hits.scrolls(Scroller::Board, laid.extent);
    if items.is_empty() {
        let said = match board.query().is_empty() {
            true => "nothing here",
            false => "no match",
        };
        let [line, _] = column_in(
            laid.body,
            [Spec::default().height(ctx.tokens.row), Spec::fill()],
        );
        let line = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        Label::new(said, ctx.styles.small(Role::Faint)).draw(ctx, line);
    }
    if let Some(at) = board.drop.filter(|_| ui.carried().is_some()) {
        landing(ctx, &laid, (at, items.len()));
    }
}

/// The rule where a carried task would land, between the rows it moves between.
fn landing(ctx: &mut Ctx, laid: &groove_ui_kit::widgets::Laid, (at, count): (usize, usize)) {
    if count == 0 {
        return;
    }
    let thick = ctx.tokens.hairline * 2.0;
    let rule = match at < count {
        true => groove_ui_kit::shape::band(laid.across(at), -thick / 2.0, thick),
        false => {
            let last = laid.across(count - 1);
            groove_ui_kit::shape::band(last, last.h - thick / 2.0, thick)
        }
    };
    ctx.clipped(laid.body, |ctx| {
        groove_ui_kit::shape::ground(ctx, rule, Ground::Solid(Role::Working));
    });
}

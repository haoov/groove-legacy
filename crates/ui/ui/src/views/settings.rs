//! Settings: a panel over the session, its search over a pane of the grid, the sections pinned.

mod clusters;
pub mod draft;
mod grid;
mod metrics;
pub mod rows;

use groove_controllers::AppState;
use groove_gfx::{Align, Edges, Rect};
use groove_types::Stamped;

pub use draft::Draft;
pub(crate) use grid::SettingsPane;
pub use rows::Section;

use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::{Cached, Counted, Place};
use crate::hit::Target;
use crate::views::session::diff::finder;
use groove_ui_kit::base::ground::Ground;
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::widgets::{Corner, Depth, Pane, Search, focus_ring, panel_at, screen};

use crate::components::Input;

/// What Settings remembers while it stands open.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct SettingsUi {
    pub open: bool,
    /// Setup was offered at start, or the user acted before it could be.
    pub offered: bool,
    /// The keyboard is in the search.
    pub typing: bool,
    pub place: Place,
    pub(crate) counted: Counted,
    pub(crate) built: Cached<grid::Built>,
    pub form: Stamped<Form>,
}

/// What the rows read of Settings' own state.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Form {
    pub section: Section,
    pub search: Input,
    /// A source being turned on.
    pub draft: Option<Draft>,
    /// The action whose new chord the next key is.
    pub binding: Option<crate::keymap::Action>,
}

/// The panel centred on the window: the search, the pane, the sign-in's terminal under it.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    if !ui.settings.open {
        return;
    }
    groove_ui_kit::widgets::dimmed(ctx, false);
    let place = panel(ctx.window, &ctx.tokens);
    let pane = Pane::new().depth(Depth::Floating);
    let paned = panel_at(
        ctx,
        (place.x, place.y),
        Corner::TopLeft,
        (place.w, place.h),
        pane,
    );
    ctx.hit(paned.rect, Target::SettingsPanel);
    focus_ring(ctx, paned.rect);
    let mut column = paned.room.pad(Edges::all(ctx.tokens.sm));
    let settings = &ui.settings;
    let search = Search::new(
        settings.form.search.typing(),
        Target::SettingsSearch,
        settings.typing,
    );
    let field = finder::row_over(ctx, &mut column, search.hint("search a setting"), None);
    if let Some(terminal) = app.config.login.as_ref() {
        let pane = login_pane(ctx.window, &ctx.tokens);
        groove_ui_kit::shape::ground(ctx, pane, Ground::Deep);
        ctx.hit(pane, Target::Login);
        let inside = pane.pad(Edges::all(ctx.tokens.sm));
        screen(ctx, pane, (inside.x, inside.y), (&terminal.screen(), true));
        let above = Spec::default().height(pane.y - ctx.tokens.sm - column.y);
        [column, _] = column_in(column, [above, Spec::fill()]);
    }
    let drawn = crate::grid::drawn::<SettingsPane>(ctx, app, ui, column);
    let found = drawn
        .and_then(|_| settings.built.last())
        .map(|one| one.found());
    if let Some(found) = found.filter(|_| !settings.form.search.is_empty()) {
        finder::count(ctx, field, &format!("{found} found"));
    }
}

fn panel(window: Rect, tokens: &Tokens) -> Rect {
    let place = window.pad(Edges::all(tokens.modal_top / 2.0));
    let wide = place.w.min(tokens.board);
    place.align((wide, place.h), Align::Center, Align::Start)
}

/// Where the sign-in's terminal stands: the lower half of the panel.
pub(crate) fn login_pane(window: Rect, tokens: &Tokens) -> Rect {
    let inner = panel(window, tokens).pad(Edges::all(tokens.md));
    let [_, lower] = column_in(inner, [Spec::fill(), Spec::fill()]);
    lower
}

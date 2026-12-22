//! A menu as a pane of the grid on its glass: a row a choice, the held row the one picked.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::kept_in;
use groove_ui_kit::widgets::{Corner, menu_pane};

use crate::ctx::Ctx;
use crate::grid::{Blocks, Grid, Pane, Place, Row, Span, drawn, key_of, width};
use crate::hit::{Hits, Scroller, Target, chat::Laid};
use crate::{Menu, Of, Ui};

/// The menu's rows: its head while it has one, a row a choice, then the row's actions.
pub(crate) struct Offers<'a> {
    menu: &'a Menu,
    head: Option<&'static str>,
    rows: Vec<(&'a str, Role, bool)>,
    own: usize,
}

impl<'a> Offers<'a> {
    fn of(menu: &'a Menu) -> Self {
        let labels = super::rows(&menu.of);
        let rows = labels
            .into_iter()
            .enumerate()
            .map(|(at, label)| match &menu.of {
                Of::Hues(_) => (label, Role::Hue(groove_types::Hue::ALL[at]), false),
                Of::Models { rows, .. } => (label, Role::Text, rows[at].current),
                _ => (label, Role::Text, false),
            });
        let head = matches!(menu.of, Of::Models { .. }).then_some("MODEL");
        let mut rows: Vec<_> = rows.collect();
        let own = rows.len();
        rows.extend(menu.acts.iter().map(|one| (one.label, Role::Text, false)));
        Self {
            menu,
            head,
            rows,
            own,
        }
    }

    /// The cells its widest row takes.
    fn widest(&self) -> usize {
        let current = width("current") + 1;
        let keyed = usize::from(!self.menu.acts.is_empty()) * 3;
        let each = self
            .rows
            .iter()
            .map(|(label, _, on)| width(label) + usize::from(*on) * current + keyed);
        each.max().unwrap_or_default()
    }

    fn tall(&self) -> usize {
        self.rows.len() + usize::from(self.head.is_some())
    }
}

impl Blocks for Offers<'_> {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.tall()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        let at = match (self.head, at.checked_sub(1)) {
            (Some(head), None) => {
                return vec![Row::of(vec![Span::gap(1), Span::thin(head, Role::Ghost)])];
            }
            (Some(_), Some(at)) => at,
            (None, _) => at,
        };
        let (label, role, current) = self.rows[at];
        let mut row = Row::of(vec![Span::gap(1), Span::thin(label, role)]);
        if current {
            row.end = vec![Span::thin("CURRENT", Role::Accent), Span::gap(1)];
        }
        if let Some(act) = at
            .checked_sub(self.own)
            .and_then(|at| self.menu.acts.get(at))
        {
            row.end = vec![Span::named(act.key.to_string(), Role::Accent), Span::gap(1)];
        }
        row.target = Some(Target::MenuRow(at));
        vec![row]
    }

    fn size(&self, _at: usize) -> Option<usize> {
        Some(1)
    }

    fn key(&self, at: usize) -> u64 {
        let opened = self.menu.opened.get();
        let Some(row) = at.checked_sub(usize::from(self.head.is_some())) else {
            return key_of((opened, "head"));
        };
        let label = &self.rows[row].0;
        let same = self.rows[..row]
            .iter()
            .filter(|one| one.0 == *label)
            .count();
        key_of((opened, label, same))
    }

    fn revision(&self) -> u64 {
        self.menu.opened.get()
    }
}

pub(crate) struct MenuPane;

impl Pane for MenuPane {
    type Blocks<'a> = Offers<'a>;
    const SCROLLER: Scroller = Scroller::Popup;

    fn grid<'a>(_app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Offers<'a>>> {
        let offers = Offers::of(ui.menu()?);
        Some(Grid::kept(offers, &ui.popup.counted, cols))
    }

    fn place(ui: &Ui) -> &Place {
        &ui.popup.place
    }

    fn place_mut(ui: &mut Ui) -> &mut Place {
        &mut ui.popup.place
    }

    fn laid(hits: &Hits) -> &Laid {
        hits.popup()
    }

    fn laid_mut(hits: &mut Hits) -> &mut Laid {
        hits.popup_mut()
    }

    fn room(_ctx: &mut Ctx, area: Rect) -> Rect {
        area
    }
}

/// The menu on its glass, its corner at the point it was asked from, kept in the window.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, open: &Menu) {
    let offers = Offers::of(open);
    let cell = ctx.cell;
    let wide = match offers.head {
        Some(_) => ctx.tokens.aside_far,
        None => (offers.widest() + 2) as f32 * cell.width,
    };
    let (wide, tall) = (
        wide.max(ctx.tokens.menu),
        offers.tall() as f32 * cell.height,
    );
    let at = match open.corner {
        Corner::TopLeft => open.at,
        Corner::TopRight => (open.at.0 - wide, open.at.1),
        Corner::BottomLeft => (open.at.0, open.at.1 - tall),
        Corner::BottomRight => (open.at.0 - wide, open.at.1 - tall),
    };
    let card = kept_in(at, (wide, tall), ctx.window);
    ctx.layer();
    menu_pane(ctx, card);
    drawn::<MenuPane>(ctx, app, ui, card);
}

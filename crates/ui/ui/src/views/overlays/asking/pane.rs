//! The popup's rows on the grid: the act and its object, where, what follows, what it sets, the answers.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::{Depth, Pane as Glass, focus_ring, modal};

use super::{Sets, Words, asked};
use crate::ctx::Ctx;
use crate::grid::{Blocks, Field, Grid, Pane, Place, Row, Span, drawn, key_of};
use crate::hit::{Hits, Scroller, Target, chat::Laid};
use crate::{Asking, Ui};

/// The popup's rows, each under the key of what it shows.
pub(crate) struct Asked {
    rows: Vec<(u64, Row<'static>)>,
    revision: u64,
}

impl Blocks for Asked {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.rows.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        vec![self.rows[at].1.clone()]
    }

    fn size(&self, _at: usize) -> Option<usize> {
        Some(1)
    }

    fn key(&self, at: usize) -> u64 {
        self.rows[at].0
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// The rows of what `asked` says, the blank rows between its parts included.
fn rows(asked: Words) -> Vec<(u64, Row<'static>)> {
    let role = if asked.bad {
        Role::Bad
    } else {
        Role::Attention
    };
    let act = Span::named(asked.act.to_uppercase(), role);
    let mut rows = vec![(
        0,
        Row::of(vec![
            act,
            Span::gap(1),
            Span::thin(asked.object, Role::Text),
        ]),
    )];
    if !asked.place.is_empty() {
        rows.push((1, Row::of(vec![Span::thin(asked.place, Role::Ghost)])));
    }
    rows.push((2, Row::blank()));
    if let Some(said) = asked.said {
        rows.push((3, Field::state(said, Role::Muted).row()));
    }
    if let Some(sets) = asked.sets {
        rows.push((4, set(sets)));
    }
    rows.push((5, Row::blank()));
    rows.push((6, answers(asked.yes, role)));
    rows
}

/// A scale's count between its steps, or a sync's prune.
fn set(sets: Sets) -> Row<'static> {
    let (label, field) = match sets {
        Sets::Count(count) => {
            let less = (count > 0).then_some(Target::Step(-1));
            let more = Target::Step(1);
            let shown = count.to_string();
            ("Replicas", Field::Count { shown, less, more })
        }
        Sets::Prune(prune) => (
            "Prune what left the sources",
            Field::switch(prune, Target::ArgoPrune),
        ),
    };
    let mut row = field.row();
    row.spans
        .splice(0..0, [Span::thin(label, Role::Muted), Span::gap(2)]);
    row
}

/// `[YES] ENTER  [KEEP] ESC` at the row's end.
fn answers(yes: String, role: Role) -> Row<'static> {
    let mut row = Row::blank();
    let yes = Field::Pick {
        shown: yes.to_uppercase(),
        role,
        target: Target::Confirm,
    };
    let keep = Field::Pick {
        shown: "KEEP".into(),
        role: Role::Text,
        target: Target::Cancel,
    };
    row.end.extend(yes.spans());
    row.end
        .extend([Span::gap(1), Span::thin("ENTER", Role::Ghost), Span::gap(2)]);
    row.end.extend(keep.spans());
    row.end
        .extend([Span::gap(1), Span::thin("ESC", Role::Ghost)]);
    row.enter = Some(Target::Confirm);
    row
}

pub(crate) struct AskPane;

impl Pane for AskPane {
    type Blocks<'a> = Asked;
    const SCROLLER: Scroller = Scroller::Popup;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Asked>> {
        let asked = Asked {
            rows: rows(asked(app, ui.asking()?)),
            revision: key_of((
                ui.popup.asked.get(),
                app.cluster.stamp(),
                app.config.revision,
            )),
        };
        Some(Grid::kept(asked, &ui.popup.counted, cols))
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

    fn room(ctx: &mut Ctx, area: Rect) -> Rect {
        area.pad(Edges::xy(ctx.tokens.md, ctx.tokens.sm))
    }
}

/// The popup in the middle of the window, the window dimmed under it.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, ask: &Asking) {
    let rows = rows(asked(app, ask));
    let (cell, md, sm) = (ctx.cell, ctx.tokens.md, ctx.tokens.sm);
    let widest = rows
        .iter()
        .map(|(_, row)| row.width() + width_of_end(row))
        .max();
    let wide = widest.unwrap_or_default() as f32 * cell.width + md * 2.0;
    let wide = ctx.tokens.modal.max(wide).min(ctx.window.w);
    let height = rows.len() as f32 * cell.height + sm * 2.0;
    let top = ((ctx.window.h - height) / 2.0).max(0.0);
    let paned = modal(
        ctx,
        (wide, height),
        top,
        Glass::new().depth(Depth::Floating),
    );
    ctx.hit(paned.rect, Target::Popup);
    focus_ring(ctx, paned.rect);
    drawn::<AskPane>(ctx, app, ui, paned.room);
}

/// The cells a row's end takes, a cell apart from its start.
fn width_of_end(row: &Row) -> usize {
    let end: usize = row.end.iter().map(Span::width).sum();
    end + usize::from(end > 0)
}

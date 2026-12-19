//! The `?` popup on the grid: the keys of the region that has them, grouped, narrowed as one types.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::{Depth, Pane as Glass, focus_ring, modal};

use crate::components::Input;
use crate::ctx::Ctx;
use crate::grid::rule::cut;
use crate::grid::{Blocks, Grid, Ground, Pane, Place, Row, Span, drawn, key_of, width};
use crate::hit::{Hits, Scroller, Target, chat::Laid};
use crate::keymap::{Keymap, Line, listed};
use crate::{Overlay, Region, Ui};

/// The rows over the keys: the head, the filter and a blank row.
const PINNED: usize = 3;

/// One cell of a column: a group's name, or one of its keys.
enum Entry<'a> {
    Group(&'static str),
    Key(&'a Line),
}

/// The popup's rows: the head, the filter, then the keys in two columns.
pub(crate) struct Listed {
    rows: Vec<Row<'static>>,
    revision: u64,
}

impl Blocks for Listed {
    type Target = crate::hit::Target;

    fn count(&self) -> usize {
        self.rows.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        vec![self.rows[at].clone()]
    }

    fn size(&self, _at: usize) -> Option<usize> {
        Some(1)
    }

    fn key(&self, at: usize) -> u64 {
        key_of(("keys", at))
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

fn filter(ui: &Ui) -> Option<&Input> {
    match &ui.overlay {
        Some(Overlay::Keys(filter)) => Some(filter),
        _ => None,
    }
}

fn listed_of(app: &AppState, ui: &Ui, filter: &Input, cols: usize) -> Listed {
    let region = ui.region(app);
    let keymap = Keymap::of(app.config.config.as_ref());
    let lines = listed(region, &keymap, filter.text());
    let mut rows = vec![head(region), typed(filter), Row::blank()];
    rows.extend(columns(&entries(&lines), cols));
    Listed {
        rows,
        revision: key_of((
            (filter.text(), filter.before(), filter.selected()),
            (app.config.revision, cols, word(region)),
        )),
    }
}

fn head(region: Region) -> Row<'static> {
    Row::of(vec![
        Span::named("KEYS", Role::Accent),
        Span::gap(1),
        Span::thin(word(region), Role::Faint),
    ])
}

/// What is typed to narrow the keys, its caret and selection, or how to.
fn typed(filter: &Input) -> Row<'static> {
    let mark = Span::thin("› ", Role::Accent);
    let mut row = match filter.is_empty() {
        true => Row::of(vec![mark, Span::thin("type to narrow", Role::Ghost)]),
        false => Row::of(vec![
            mark,
            Span::thin(filter.text().to_string(), Role::Text),
        ]),
    };
    let (caret, selected) = filter.typing().cells();
    row.caret = Some(2 + caret);
    row.selected = selected.map(|(from, to)| (2 + from, 2 + to));
    row.ground = Ground::Well;
    row
}

/// The groups in order, each name before its keys.
fn entries(lines: &[Line]) -> Vec<Entry<'_>> {
    let mut entries = Vec::new();
    for line in lines {
        let last = entries.iter().rev().find_map(|one| match one {
            Entry::Key(key) => Some(key.group),
            Entry::Group(_) => None,
        });
        if last != Some(line.group) {
            entries.push(Entry::Group(line.group));
        }
        entries.push(Entry::Key(line));
    }
    entries
}

/// The entries in two columns, a row a pair.
fn columns(entries: &[Entry], cols: usize) -> Vec<Row<'static>> {
    let half = entries.len().div_ceil(2);
    let (first, second) = entries.split_at(half.min(entries.len()));
    let wide = cols.saturating_sub(1) / 2;
    let keys = entries.iter().filter_map(|one| match one {
        Entry::Key(line) => Some(width(&line.keys)),
        Entry::Group(_) => None,
    });
    let keys = keys.max().unwrap_or_default() + 2;
    let rows = first.iter().enumerate().map(|(at, left)| {
        let mut spans = cell(left, (keys, wide));
        if let Some(right) = second.get(at) {
            spans.push(Span::gap(1));
            spans.extend(cell(right, (keys, wide)));
        }
        Row::of(spans)
    });
    rows.collect()
}

/// One entry on `wide` cells, a key's label after `keys` cells.
fn cell(entry: &Entry, (keys, wide): (usize, usize)) -> Vec<Span<'static>> {
    let (said, mut spans) = match entry {
        Entry::Group(name) => {
            let name = cut(&name.to_uppercase(), wide);
            (width(&name), vec![Span::thin(name, Role::Faint)])
        }
        Entry::Key(line) => {
            let label = cut(line.label, wide.saturating_sub(keys));
            let gap = keys.saturating_sub(width(&line.keys));
            let said = width(&line.keys) + gap + width(&label);
            let spans = vec![
                Span::thin(line.keys.clone(), Role::Accent),
                Span::gap(gap),
                Span::thin(label, Role::Muted),
            ];
            (said, spans)
        }
    };
    spans.push(Span::gap(wide.saturating_sub(said)));
    spans
}

pub(crate) struct KeysPane;

impl Pane for KeysPane {
    type Blocks<'a> = Listed;
    const SCROLLER: Scroller = Scroller::Popup;

    fn grid<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Option<Grid<Listed>> {
        let listed = listed_of(app, ui, filter(ui)?, cols);
        Some(Grid::kept(listed, &ui.popup.counted, cols).pinning(PINNED))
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

/// The popup under the window's top, the window dimmed under it, as tall as its rows.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, filter: &Input) {
    let (cell, sm) = (ctx.cell, ctx.tokens.sm);
    let cols = (ctx.tokens.palette / cell.width) as usize;
    let rows = listed_of(app, ui, filter, cols).rows.len();
    let most = ctx.window.h - ctx.tokens.modal_top - ctx.tokens.xl;
    let height = (rows as f32 * cell.height + sm * 2.0).min(most);
    let glass = Glass::new().depth(Depth::Floating);
    let paned = modal(
        ctx,
        (ctx.tokens.palette, height),
        ctx.tokens.modal_top,
        glass,
    );
    ctx.hit(paned.rect, Target::Popup);
    focus_ring(ctx, paned.rect);
    drawn::<KeysPane>(ctx, app, ui, paned.room);
}

/// The region, as the popup's head names it.
fn word(region: Region) -> &'static str {
    match region {
        Region::Rail => "the rail",
        Region::Sidebar => "the sidebar",
        Region::Code => "the code",
        Region::Table => "the list",
        Region::Object => "the object",
        Region::Chat => "the conversation",
        Region::Forge => "the MR",
        Region::Overview => "the overview",
        Region::Reading => "the middle",
        Region::Terminal => "the terminal",
    }
}

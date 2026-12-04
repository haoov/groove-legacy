//! The charts on their grid: where each stands, the one held, and the grid's cells.

use groove_controllers::session_service::Open;
use groove_gfx::Rect;
use groove_types::{COLUMNS, Place, grid};
use groove_ui_kit::base::tokens::Tokens;
use groove_ui_kit::layout::Cells;

/// A card held by its head or its corner, `grip` from that point, taken at `from`, landing at `to`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Drag {
    pub id: i64,
    pub sizing: bool,
    pub grip: (f32, f32),
    pub from: Place,
    pub to: Place,
}

pub(crate) fn cells(tokens: &Tokens, area: Rect, offset: f32) -> Cells {
    Cells {
        area,
        columns: COLUMNS,
        row: tokens.row,
        gap: tokens.md,
        offset,
    }
}

/// Too narrow for two cards abreast: they stand one under another, full width, and stay put.
pub(crate) fn stacked(tokens: &Tokens, area: Rect) -> bool {
    area.w < tokens.aside_far * 2.0
}

/// Each chart's cells as drawn: settled, around the one held, or stacked.
pub(crate) fn laid(open: &Open, drag: Option<&Drag>, stacked: bool) -> Vec<(i64, Place)> {
    let places: Vec<(i64, Place)> = open.charts.iter().map(|one| (one.id, one.place)).collect();
    let laid = match drag.filter(|_| !stacked) {
        Some(held) => grid::moved(&places, held.id, held.to),
        None => grid::settled(&places),
    };
    match stacked {
        true => stack(laid),
        false => laid,
    }
}

fn stack(laid: Vec<(i64, Place)>) -> Vec<(i64, Place)> {
    let mut y = 0;
    laid.into_iter()
        .map(|(id, at)| {
            let one = Place {
                x: 0,
                y,
                w: COLUMNS,
                h: at.h,
            };
            y = one.bottom();
            (id, one)
        })
        .collect()
}

/// Where the held card lands with the pointer at `point`.
pub(crate) fn landing(cells: &Cells, drag: &Drag, point: (f32, f32)) -> Place {
    let from = drag.from;
    let clamp = |value: i32, most: i32| value.clamp(0, most.max(0));
    let most = i32::from(COLUMNS);
    let to = match drag.sizing {
        false => {
            let (x, y) = cells.nearest((point.0 - drag.grip.0, point.1 - drag.grip.1));
            Place {
                x: clamp(x, most - i32::from(from.w)) as u8,
                y: clamp(y, i32::from(u16::MAX)) as u16,
                ..from
            }
        }
        true => {
            let top = cells.rect((from.x, from.y), (1, 1));
            let wide = point.0 - drag.grip.0 - top.x;
            let tall = point.1 - drag.grip.1 - top.y;
            let (w, h) = cells.spans((wide, tall));
            Place {
                w: clamp(w, most - i32::from(from.x)) as u8,
                h: clamp(h, i32::from(u8::MAX)) as u8,
                ..from
            }
        }
    };
    to.kept()
}

//! A menu's rows run its whole width, and a click at its side edge hits one.

use groove_gfx::{Fonts, Frame};

use crate::hit::Target;
use crate::tests::{app, metrics};
use crate::{Corner, Menu, Of, Overlay, Ui, view};

#[test]
fn a_menu_s_rows_span_its_whole_width_and_a_click_at_its_side_edge_hits_one() {
    let app = app();
    let ui = Ui {
        overlay: Some(Overlay::Menu(Menu {
            at: (200.0, 200.0),
            corner: Corner::TopLeft,
            of: Of::LogRanges,
        })),
        ..Ui::default()
    };
    let (frame, hits): (Frame, _) =
        view(&app, &ui, metrics(1600, 1000, 1.0), &mut Fonts::embedded());
    let pane = frame
        .layers()
        .iter()
        .rev()
        .find_map(|layer| layer.glass.last());
    let pane = pane.expect("the menu's glass").rect;
    let first = hits.rect_of(&Target::MenuRow(0)).expect("a first row");
    let second = hits.rect_of(&Target::MenuRow(1)).expect("a second row");
    assert_eq!((first.x, first.w, first.y), (pane.x, pane.w, pane.y));
    assert_eq!(second.y, first.bottom(), "no gap between the rows");
    let middle = first.y + first.h / 2.0;
    assert_eq!(hits.at(pane.x + 0.5, middle), Some(Target::MenuRow(0)));
    assert_eq!(
        hits.at(pane.right() - 0.5, middle),
        Some(Target::MenuRow(0))
    );
}

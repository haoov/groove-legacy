//! A menu's rows run its whole width, and a click at its side edge hits one.

use groove_gfx::{Fonts, Frame};

use crate::hit::Target;
use crate::input::Key;
use crate::tests::{app, metrics};
use crate::{Corner, Menu, Of, Overlay, Ui, view};

#[test]
fn a_menu_s_rows_span_its_whole_width_and_a_click_at_its_side_edge_hits_one() {
    let app = app();
    let ui = Ui {
        overlay: Some(Overlay::Menu(Menu {
            at: (200.0, 200.0),
            corner: Corner::TopLeft,
            opened: Default::default(),
            acts: Vec::new(),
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

#[test]
fn j_walks_a_menu_s_rows_and_enter_picks_the_one_held() {
    let app = app();
    let mut ui = Ui {
        overlay: Some(Overlay::Menu(Menu {
            at: (200.0, 200.0),
            corner: Corner::TopLeft,
            opened: Default::default(),
            acts: Vec::new(),
            of: Of::Listing(false),
        })),
        ..Ui::default()
    };
    let (_, hits) = crate::tests::render(&app, &ui, crate::tests::window());
    let key = |key| crate::input::Input::Key {
        key,
        mods: Default::default(),
    };
    let window = crate::tests::window();
    crate::input::handle(key(Key::Char('j')), &mut ui, &app, &hits, window);
    assert!(ui.menu().is_some(), "j walks, the menu stays");
    crate::input::handle(key(Key::Enter), &mut ui, &app, &hits, window);
    assert!(ui.menu().is_none(), "enter picks and closes it");
    assert!(ui.session.flat, "the row held was picked");
}

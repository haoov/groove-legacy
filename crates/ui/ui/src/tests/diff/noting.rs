//! The menu a right click opens on lines.

mod asking;

use groove_gfx::Fonts;
use groove_types::{Caret, Selection};

use super::*;

/// The right button on the row `line` of the open file.
fn asked(app: &AppState, ui: &mut Ui, line: usize) {
    let (_, hits) = view(app, ui, window(), &mut Fonts::embedded());
    let rect = hits.rect_of(&Target::Code).expect("the rows");
    let y = rect.y + Tokens::new(1.0).line * line as f32 + 1.0;
    handle(
        Input::Menu {
            x: rect.x + 200.0,
            y,
        },
        ui,
        app,
        &hits,
        window(),
    );
}

#[test]
fn a_right_click_in_the_rows_asks_about_that_line() {
    let app = opened();
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    asked(&app, &mut ui, 1);
    assert_eq!(
        ui.menu().map(|menu| &menu.of),
        Some(&crate::Of::Line {
            path: "src/lib.rs".into(),
            lines: (1, 1),
        })
    );
}

#[test]
fn a_right_click_inside_a_selection_asks_about_all_of_it() {
    let mut app = opened();
    let file = app.workspace.active_mut().expect("the open file");
    file.new.holding(Selection {
        anchor: Caret::new(0, 0),
        head: Caret::new(2, 1),
    });
    let mut ui = on_diff();
    ui.session.view = crate::views::session::View::Files;
    asked(&app, &mut ui, 1);
    assert_eq!(
        ui.menu().map(|menu| &menu.of),
        Some(&crate::Of::Line {
            path: "src/lib.rs".into(),
            lines: (0, 2),
        })
    );
}

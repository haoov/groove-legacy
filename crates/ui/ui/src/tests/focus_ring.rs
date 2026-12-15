//! The region that has the keys stands in a thin accent ring; the agent shows them by its caret.

use groove_gfx::{Color, Fonts, Frame, Rect};
use groove_ui_kit::base::style::{Role, Styles};
use groove_ui_kit::base::tokens::Tokens;

use crate::layout::Layout;
use crate::tests::{full_app, window};
use crate::views::session::View;
use crate::{Focus, Ui, view};

/// Where a region stands in the layout.
type Around = fn(&Layout) -> Rect;

fn styles(app: &groove_controllers::AppState) -> Styles {
    Styles::new(app.config.theme(), Tokens::new(1.0))
}

/// Every quad of the frame in `color`.
fn in_colour(frame: &Frame, color: Color) -> Vec<Rect> {
    let quads = frame.layers().iter().flat_map(|one| one.quads.iter());
    quads
        .filter(|quad| quad.color == color)
        .map(|quad| quad.rect)
        .collect()
}

#[test]
fn the_ring_stands_around_the_region_that_has_the_keys_and_nowhere_else() {
    let app = full_app();
    let focus = styles(&app).focus();
    let cases: [(Focus, Around); 3] = [
        (Focus::Rail, |one| one.sessions),
        (Focus::Sidebar, |one| one.sidebar),
        (Focus::Drawer, |one| one.manual),
    ];
    for (keys, around) in cases {
        let mut ui = Ui {
            focus: keys,
            ..Ui::default()
        };
        ui.session.view = View::Diff;
        let (frame, _) = view(&app, &ui, window(), &mut Fonts::embedded());
        let expected = around(&Layout::of(window(), &ui));
        assert!(!expected.is_empty(), "{keys:?} stands open");
        assert_eq!(
            in_colour(&frame, focus),
            [expected],
            "{keys:?}: one ring, around it"
        );
    }
}

#[test]
fn the_open_prompt_stands_in_the_ring() {
    let mut app = crate::tests::agent::asking(Vec::new());
    crate::tests::agent::headless(&mut app);
    let mut ui = Ui {
        focus: Focus::Drawer,
        ..Ui::default()
    };
    ui.set_input(Some(crate::views::session::agent_pane::Band::Agent));
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let prompt = hits
        .rect_of(&crate::hit::Target::Prompt)
        .expect("the prompt");
    let ring = in_colour(&frame, styles(&app).focus());
    let left = ring.iter().map(|one| one.x).fold(f32::MAX, f32::min);
    let top = ring.iter().map(|one| one.y).fold(f32::MAX, f32::min);
    let right = ring.iter().map(|one| one.right()).fold(f32::MIN, f32::max);
    let bottom = ring.iter().map(|one| one.bottom()).fold(f32::MIN, f32::max);
    let around = Rect::new(left, top, right - left, bottom - top);
    assert!(
        around.contains(prompt.x, prompt.y)
            && around.contains(prompt.right() - 1.0, prompt.bottom() - 1.0),
        "the command line's ring goes around the agent's line"
    );
}

#[test]
fn a_selection_stays_neutral_in_the_region_that_has_the_keys() {
    let app = full_app();
    let ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let row = hits.rect_of(&crate::hit::Target::Session(groove_types::SessionId::new(
        "a",
    )));
    let row = row.expect("the selected row");
    let styles = styles(&app);
    assert!(
        in_colour(&frame, styles.glass_chosen()).contains(&row),
        "held, neutral"
    );
    let accent = styles.color(Role::Accent);
    let lit = frame.layers().iter().flat_map(|one| one.quads.iter());
    assert!(
        !lit.into_iter()
            .any(|quad| quad.rect == row && quad.color.with_alpha(255) == accent.with_alpha(255)),
        "no accent under it"
    );
}

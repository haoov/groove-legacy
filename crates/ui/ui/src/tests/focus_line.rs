//! The region that has the keys has its edge in the accent, and its line says the key mode.

use groove_gfx::{Color, Fonts, Frame, Rect};
use groove_ui_kit::base::style::{Role, Styles};
use groove_ui_kit::base::tokens::Tokens;

use crate::hit::Target;
use crate::input::Key;
use crate::layout::Layout;
use crate::tests::{ALT, click, full_app, press, window};
use crate::views::session::View;
use crate::views::session::agent_pane::Band;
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
fn only_the_region_with_the_keys_has_its_edge_in_the_accent() {
    let app = full_app();
    let on = styles(&app).focus();
    let cases: [(Focus, Around); 4] = [
        (Focus::Rail, |one| one.sessions),
        (Focus::Middle, |one| one.agent),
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
        let region = around(&Layout::of(window(), &ui));
        assert_eq!(in_colour(&frame, on), [region], "{keys:?}: its edge alone");
    }
}

#[test]
fn in_a_split_only_the_pane_with_the_keys_says_the_key_mode() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    ui.settle(&app);
    press(Key::Char('|'), ALT, &mut ui, &app);
    assert!(ui.session.is_split());
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let texts = frame.layers().iter().flat_map(|one| one.texts.iter());
    let said: Vec<_> = texts.filter(|run| run.text == "NORMAL").collect();
    assert_eq!(said.len(), 1, "one key mode");
    let keyed = hits
        .rect_of(&Target::Half(ui.session.view))
        .expect("its pane");
    assert!(
        keyed.contains(said[0].clip.x, said[0].clip.y),
        "in its pane"
    );
}

#[test]
fn the_drawer_s_line_picks_its_input() {
    let mut app = crate::tests::agent::asking(Vec::new());
    crate::tests::agent::headless(&mut app);
    let mut ui = Ui::default();
    let tab = |band| Target::DrawerInput(band);
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let agent = hits
        .rect_of(&tab(Some(Band::Agent)))
        .expect("the agent tab");
    click(agent, &mut ui, &app, &hits);
    assert_eq!((ui.focus, ui.input()), (Focus::Drawer, Some(Band::Agent)));
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let terminal = hits.rect_of(&tab(None)).expect("the terminal tab");
    click(terminal, &mut ui, &app, &hits);
    assert_eq!((ui.focus, ui.input()), (Focus::Drawer, None));
}

#[test]
fn a_selection_stays_neutral_in_the_region_that_has_the_keys() {
    let app = full_app();
    let ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let (frame, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let row = hits.rect_of(&Target::Session(groove_types::SessionId::new("a")));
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

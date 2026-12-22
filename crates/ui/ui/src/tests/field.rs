//! A one-line field: it edits with the code's keys, and is modal as the code is.

use groove_controllers::AppState;

use crate::input::{Key, Modifiers};
use crate::tests::{changed_files, full_app, press};

const CTRL: Modifiers = Modifiers {
    ctrl: true,
    shift: false,
    alt: false,
};

/// The Files tree with the keys, a new file's name asked.
fn naming() -> (AppState, crate::Ui) {
    use crate::views::session::{NameFor, Naming};
    let mut app = full_app();
    changed_files(
        &mut app,
        &[("src/a.rs", "let one = 1;\n", "let one = 2;\n")],
    );
    let mut ui = crate::Ui::default();
    ui.session.view = crate::views::session::View::Files;
    ui.focus = crate::Focus::Sidebar;
    *ui.session.naming = Some(Naming::new(NameFor::File, "src", ""));
    (app, ui)
}

fn query(ui: &crate::Ui) -> Option<String> {
    let naming = ui.session.naming.as_ref()?;
    Some(naming.field.text().to_string())
}

#[test]
fn a_field_edits_with_the_code_s_keys() {
    let (app, mut ui) = naming();
    crate::tests::typed("one two", &mut ui, &app);
    press(Key::Char('a'), CTRL, &mut ui, &app);
    crate::tests::typed("x", &mut ui, &app);
    assert_eq!(
        query(&ui).as_deref(),
        Some("x"),
        "all selected, then typed over"
    );
    press(Key::Char('z'), CTRL, &mut ui, &app);
    assert_eq!(query(&ui).as_deref(), Some("one two"), "and undone");
}

#[test]
fn esc_stops_typing_in_a_field_and_a_second_esc_leaves_it() {
    let (app, mut ui) = naming();
    crate::tests::typed("one", &mut ui, &app);
    let plain = Modifiers::default();
    press(Key::Escape, plain, &mut ui, &app);
    assert_eq!(query(&ui).as_deref(), Some("one"), "still open, in NORMAL");
    for key in [
        Key::Char('Q'),
        Key::Char('h'),
        Key::Char('i'),
        Key::Char('X'),
    ] {
        press(key, plain, &mut ui, &app);
    }
    assert_eq!(
        query(&ui).as_deref(),
        Some("oXne"),
        "esc stood on the last letter, h moved, i typed"
    );
    press(Key::Escape, plain, &mut ui, &app);
    press(Key::Escape, plain, &mut ui, &app);
    assert_eq!(query(&ui), None, "the second esc leaves");
}

#[test]
fn a_field_draws_its_caret_as_a_bar_and_its_text_alone() {
    use crate::tests::window;
    use groove_ui_kit::base::style::{Role, Styles};
    use groove_ui_kit::base::tokens::Tokens;

    let (app, mut ui) = naming();
    crate::tests::typed("one", &mut ui, &app);
    let (frame, _) = crate::view(&app, &ui, window(), &mut groove_gfx::Fonts::embedded());
    let texts: Vec<&str> = frame
        .layers()
        .iter()
        .flat_map(|layer| &layer.texts)
        .map(|one| one.text.as_str())
        .collect();
    assert!(texts.contains(&"one"), "{texts:?}");
    assert!(!texts.iter().any(|one| one.contains('\u{2502}')));
    let accent = Styles::new(app.config.theme(), Tokens::new(1.0)).color(Role::Accent);
    let quads = frame.layers().iter().flat_map(|layer| &layer.quads);
    let bars: Vec<_> = quads
        .filter(|quad| quad.color == accent && quad.rect.h > quad.rect.w)
        .collect();
    let mut typed = frame.layers().iter().flat_map(|layer| &layer.texts);
    let one = typed.rfind(|run| run.text == "one").expect("the text");
    let style = one.style;
    let wide = groove_gfx::Fonts::embedded().measure("one", style.font, style.weight, style.size);
    assert!(
        bars.iter()
            .any(|bar| (bar.rect.x - (one.x + wide)).abs() < 0.5),
        "the caret after the text, at {}: {bars:?}",
        one.x + wide
    );
}

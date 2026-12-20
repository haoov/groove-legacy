use groove_gfx::Fonts;
use groove_types::SessionId;

use crate::hit::Target;
use crate::input::Key;
use crate::tests::{ALT_SHIFT, click, full_app, press, window};
use crate::views::session::View;
use crate::{Focus, Ui, view};

fn on_diff(app: &groove_controllers::AppState) -> (Ui, crate::Hits) {
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    let (_, hits) = view(app, &ui, window(), &mut Fonts::embedded());
    (ui, hits)
}

#[test]
fn a_click_hands_the_keyboard_to_the_pane_it_lands_in() {
    let app = full_app();
    let mut ui = Ui::default();
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    assert_eq!(ui.focus, Focus::Middle, "the agent has it at the start");

    let rail = hits
        .rect_of(&Target::Session(SessionId::new("a")))
        .expect("a rail row");
    click(rail, &mut ui, &app, &hits);
    assert_eq!(ui.focus, Focus::Rail);

    let agent = hits.rect_of(&Target::Agent).expect("the agent pane");
    click(agent, &mut ui, &app, &hits);
    assert_eq!(ui.focus, Focus::Middle);
}

#[test]
fn the_chord_walks_the_panes_left_to_right() {
    let app = full_app();
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    for expected in [Focus::Middle, Focus::Sidebar, Focus::Sidebar] {
        press(Key::Right, ALT_SHIFT, &mut ui, &app);
        assert_eq!(ui.focus, expected, "right stops at the last pane");
    }
    for expected in [Focus::Middle, Focus::Rail, Focus::Rail] {
        press(Key::Left, ALT_SHIFT, &mut ui, &app);
        assert_eq!(ui.focus, expected, "and left at the first");
    }
}

#[test]
fn a_key_reaches_the_agent_only_while_the_agent_has_the_keyboard() {
    let app = full_app();
    let mut ui = Ui {
        focus: Focus::Drawer,
        ..Ui::default()
    };
    ui.set_input(Some(crate::views::session::agent_pane::Band::Agent));
    let typed = press(
        Key::Char('a'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    assert!(typed.is_empty(), "nothing is sent yet");
    assert_eq!(ui.agent.prompt.text(), "a", "the agent's prompt takes it");

    ui.focus = Focus::Middle;
    let quiet = press(
        Key::Char('a'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    assert!(quiet.is_empty(), "the workspace does not pass it on");
    assert_eq!(ui.agent.prompt.text(), "a");
}

#[test]
fn the_rail_walks_its_sessions() {
    let mut app = super::rail_drag::four();
    app.session.selected = Some(groove_types::SessionId::new("c"));
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Ui::default()
    };
    let was = super::rail_keys::held(&app, &ui);
    let down = press(Key::Down, crate::input::Modifiers::default(), &mut ui, &app);
    assert!(down.is_empty(), "walking shows nothing");
    assert_ne!(super::rail_keys::held(&app, &ui), was);
}

#[test]
fn a_click_on_another_pane_takes_the_keys_from_the_find_bar() {
    let app = full_app();
    let (mut ui, hits) = on_diff(&app);
    ui.focus = Focus::Middle;
    press(
        Key::Char('/'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    assert!(ui.session.find.as_ref().is_some_and(|find| find.typing));
    let rail = hits
        .rect_of(&Target::Session(SessionId::new("a")))
        .expect("a rail row");
    click(rail, &mut ui, &app, &hits);
    assert!(ui.session.find.as_ref().is_some_and(|find| !find.typing));
    press(Key::Escape, Default::default(), &mut ui, &app);
    assert!(
        ui.session.find.is_some(),
        "Escape is the rail's, not the bar's"
    );
}

#[test]
fn a_click_on_the_overview_takes_the_keys_from_the_agent() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.view = View::Overview;
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let ground = hits.rect_of(&Target::Overview).expect("the overview");
    let (x, y) = (ground.x + ground.w / 2.0, ground.bottom() - 2.0);
    crate::tests::pressed(x, y, &mut ui, &app, &hits);
    assert_eq!(ui.focus, Focus::Middle);
    let typed = press(
        Key::Char('a'),
        crate::input::Modifiers::default(),
        &mut ui,
        &app,
    );
    assert!(typed.is_empty(), "the agent no longer hears the keys");
}

#[test]
fn alt_and_a_region_s_letter_hand_it_the_keys() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    for (key, focus) in [
        ('r', Focus::Rail),
        ('a', Focus::Drawer),
        ('o', Focus::Middle),
        ('t', Focus::Drawer),
        ('e', Focus::Sidebar),
    ] {
        press(Key::Char(key), crate::tests::ALT, &mut ui, &app);
        assert_eq!(ui.focus, focus, "alt+{key}");
    }
}

#[test]
fn a_second_press_folds_the_sidebar_away() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    press(Key::Char('e'), crate::tests::ALT, &mut ui, &app);
    assert!(!ui.session.folded && ui.focus == Focus::Sidebar);
    press(Key::Char('e'), crate::tests::ALT, &mut ui, &app);
    assert!(ui.session.folded, "folded on the second press");
    assert_eq!(ui.focus, Focus::Middle, "the keys go back to the workspace");
    press(Key::Char('e'), crate::tests::ALT, &mut ui, &app);
    assert!(!ui.session.folded && ui.focus == Focus::Sidebar, "and back");
}

#[test]
fn on_the_rail_enter_hands_the_keys_to_the_middle() {
    use crate::input::Modifiers;
    let app =
        crate::tests::agent::asking(vec![crate::tests::agent::ask("w1", "write", "src/lib.rs")]);
    let mut ui = Ui {
        focus: Focus::Rail,
        ..Default::default()
    };
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.focus, Focus::Middle, "the agent's middle");
    (ui.focus, ui.session.view) = (Focus::Rail, crate::views::session::View::Diff);
    press(Key::Enter, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.focus, Focus::Middle, "the code's");
}

#[test]
fn alt_brackets_step_through_the_views_of_the_tab_shown() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.view = View::Diff;
    press(Key::Char(']'), crate::tests::ALT, &mut ui, &app);
    assert_eq!(ui.session.view, View::Files);
    press(Key::Char(']'), crate::tests::ALT, &mut ui, &app);
    assert_eq!(ui.session.view, View::Forge, "round to the first view");
    press(Key::Char('['), crate::tests::ALT, &mut ui, &app);
    assert_eq!(ui.session.view, View::Files);

    ui.session.view = View::Overview;
    press(Key::Char(']'), crate::tests::ALT, &mut ui, &app);
    assert_eq!(ui.session.view, View::Overview, "a tab of one view stays");
}

#[test]
fn the_chord_walks_each_half_of_a_split_and_enters_the_near_one() {
    let app = full_app();
    let (mut ui, _) = on_diff(&app);
    ui.session.split(true, &[View::Diff, View::Agent]);
    ui.focus = Focus::Middle;
    let walk = [
        (Key::Right, Focus::Middle, View::Agent),
        (Key::Right, Focus::Sidebar, View::Agent),
        (Key::Left, Focus::Middle, View::Agent),
        (Key::Left, Focus::Middle, View::Diff),
        (Key::Left, Focus::Rail, View::Diff),
        (Key::Right, Focus::Middle, View::Diff),
    ];
    for (key, focus, view) in walk {
        press(key, ALT_SHIFT, &mut ui, &app);
        assert_eq!((ui.focus, ui.session.view), (focus, view));
    }
}

#[test]
fn the_chord_skips_a_folded_sidebar() {
    let app = full_app();
    let mut ui = Ui::default();
    ui.session.folded = true;
    press(Key::Right, ALT_SHIFT, &mut ui, &app);
    assert_eq!(ui.focus, Focus::Middle);
}

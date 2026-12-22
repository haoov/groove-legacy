//! A pane of the grid, on the Overview: the held row kept by what it holds, a fold, a copy, enter.

use groove_controllers::{AppState, Command, workspace};
use groove_gfx::Fonts;
use groove_types::Timestamp;

use super::overview::overview;
use super::plan::{planned, two_steps};
use crate::grid::Pane;
use crate::hit::Target;
use crate::input::{Input, Key};
use crate::tests::chat::talking;
use crate::tests::window;
use crate::views::session::overview::moded::OverviewPane;

fn key(key: Key, ui: &mut crate::Ui, app: &AppState) -> Vec<Command> {
    let (_, hits) = crate::view(app, ui, window(), &mut Fonts::embedded());
    let input = Input::Key {
        key,
        mods: Default::default(),
    };
    crate::input::handle(input, ui, app, &hits, window())
}

/// The words of the row the keys hold.
fn held(app: &AppState, ui: &crate::Ui) -> String {
    let grid = OverviewPane::grid(app, ui, 100).expect("a grid");
    let key = ui.session.overview_ui.place.held.expect("a row held");
    let at = grid.find(key).expect("the row held stands");
    grid.line(at).expect("its row").0.text(Timestamp::now())
}

/// The keys walked down from the top until they hold a row whose words start with `text`.
fn walked_to(text: &str, ui: &mut crate::Ui, app: &AppState) {
    ui.focus = crate::Focus::Middle;
    key(Key::Char('g'), ui, app);
    key(Key::Char('g'), ui, app);
    for _ in 0..60 {
        if held(app, ui).starts_with(text) {
            return;
        }
        key(Key::Char('j'), ui, app);
    }
    panic!("no row starts with {text}");
}

#[test]
fn the_held_row_stays_on_what_it_holds_when_rows_land_above_it() {
    let mut app = talking(Vec::new());
    let mut ui = overview();
    walked_to("explorer/alpha", &mut ui, &app);
    planned(&mut app, two_steps());
    assert!(held(&app, &ui).starts_with("explorer/alpha"));
}

#[test]
fn za_on_a_section_s_row_folds_it_and_holds_its_rule() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    walked_to("[ ] port the prompt", &mut ui, &app);
    key(Key::Char('z'), &mut ui, &app);
    key(Key::Char('a'), &mut ui, &app);
    assert!(ui.session.cards.contains("plan"), "the plan folded");
    assert!(held(&app, &ui).starts_with("PLAN"), "{}", held(&app, &ui));
}

#[test]
fn w_b_e_and_f_select_what_they_reach_y_copies_it_and_semicolon_keeps_the_cursor_s_cell() {
    let app = talking(Vec::new());
    let mut ui = overview();
    walked_to("explorer/alpha", &mut ui, &app);
    let copied = |text: &str| {
        let text = text.to_string();
        vec![Command::Workspace(workspace::Command::CopyText { text })]
    };
    let keys = |chars: &str, ui: &mut crate::Ui| {
        let sent = chars.chars().map(|one| key(Key::Char(one), ui, &app));
        sent.last().unwrap_or_default()
    };
    assert_eq!(keys("^ey", &mut ui), copied("explorer"), "e: the word");
    assert_eq!(
        keys("wy", &mut ui),
        copied("/"),
        "w: the next word, marks apart"
    );
    assert_eq!(keys("wy", &mut ui), copied("alpha"));
    assert_eq!(keys(";y", &mut ui), copied("a"), "the cursor's cell alone");
    assert_eq!(keys("by", &mut ui), copied("/"), "b: the word before");
    assert_eq!(keys("^f/y", &mut ui), copied("explorer/"));
    assert_eq!(keys("^3ly", &mut ui), copied("l"), "a count repeats l");
}

#[test]
fn enter_presses_what_a_click_on_the_row_presses() {
    let app = talking(Vec::new());
    let mut ui = overview();
    walked_to("+ add a step", &mut ui, &app);
    key(Key::Enter, &mut ui, &app);
    assert!(ui.session.planning.is_some(), "the new step's field opened");
}

#[test]
fn the_plan_s_rule_stays_under_the_title_while_its_steps_scroll_under_it_and_a_click_on_it_folds() {
    use groove_types::{Author, Op, Plan};
    let mut app = talking(Vec::new());
    let mut plan = Plan::default();
    let ops: Vec<Op> = (1..=60)
        .map(|at| Op::Add {
            text: format!("step {at}"),
            before: None,
        })
        .collect();
    plan.apply(&ops, Author::Agent, Timestamp::now()).unwrap();
    planned(&mut app, plan);
    let mut ui = overview();
    walked_to("[ ] step 50", &mut ui, &app);
    let (_, hits) = crate::view(&app, &ui, window(), &mut Fonts::embedded());
    let rule = Target::CardFold("plan".into());
    let at = hits.rect_of(&rule).expect("the plan's rule is drawn");
    let room = hits.overview().room;
    assert!(
        (at.y - room.y - at.h).abs() < 1.0,
        "under the pinned title: {at:?} in {room:?}"
    );
    crate::tests::click(at, &mut ui, &app, &hits);
    assert!(
        ui.session.cards.contains("plan"),
        "a click on it folds the plan"
    );
}

#[test]
fn zc_only_folds_and_zo_only_unfolds() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    walked_to("[ ] port the prompt", &mut ui, &app);
    let typed = |keys: &str, ui: &mut crate::Ui| {
        keys.chars()
            .for_each(|one| _ = key(Key::Char(one), ui, &app));
    };
    typed("zo", &mut ui);
    assert!(!ui.session.cards.contains("plan"), "zo keeps it open");
    typed("zczc", &mut ui);
    assert!(ui.session.cards.contains("plan"), "zc folds it once");
    typed("zozo", &mut ui);
    assert!(!ui.session.cards.contains("plan"), "zo opens it once");
}

#[test]
fn a_prefix_shows_the_keys_after_it_until_the_next_key() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    walked_to("[ ] port the prompt", &mut ui, &app);
    let shown = |ui: &crate::Ui| {
        let rested = crate::Metrics {
            tick: groove_ui_kit::base::tokens::WHICH_MS,
            ..window()
        };
        let (frame, _) = crate::view(&app, ui, rested, &mut Fonts::embedded());
        crate::tests::all_texts(&frame)
    };
    assert!(!shown(&ui).iter().any(|one| one == "fold or unfold"));
    key(Key::Char('z'), &mut ui, &app);
    assert!(
        shown(&ui).iter().any(|one| one == "fold or unfold"),
        "z shows za"
    );
    key(Key::Escape, &mut ui, &app);
    assert!(
        !shown(&ui).iter().any(|one| one == "fold or unfold"),
        "esc ends it"
    );
}

#[test]
fn v_and_shift_v_extend_across_rows_y_copies_and_mi_ma_select_a_value_or_an_item() {
    let mut app = talking(Vec::new());
    planned(&mut app, two_steps());
    let mut ui = overview();
    walked_to("[x] port the dock", &mut ui, &app);
    let copied = |text: &str| {
        let text = text.to_string();
        vec![Command::Workspace(workspace::Command::CopyText { text })]
    };
    let keys = |chars: &str, ui: &mut crate::Ui| {
        let sent = chars.chars().map(|one| key(Key::Char(one), ui, &app));
        sent.last().unwrap_or_default()
    };
    let said = |sent: &[Command]| match sent.first() {
        Some(Command::Workspace(workspace::Command::CopyText { text })) => text.clone(),
        _ => String::new(),
    };
    keys("$v", &mut ui);
    assert_eq!(ui.key_mode(&app), crate::KeyMode::Visual { rows: false });
    let two = "t\n  [ ]";
    assert_eq!(
        keys("j^lly", &mut ui),
        copied(two),
        "from the anchor to the cursor"
    );
    assert_eq!(ui.key_mode(&app), crate::KeyMode::Normal, "y leaves VISUAL");
    keys(";V", &mut ui);
    let rows = said(&keys("ky", &mut ui));
    let lines: Vec<&str> = rows.lines().collect();
    assert!(
        lines.len() == 2 && lines[0].starts_with("[x] port the dock"),
        "{rows}"
    );
    assert!(
        lines[1].starts_with("[ ] port the prompt"),
        "V: whole rows: {rows}"
    );
    keys("vl", &mut ui);
    key(Key::Escape, &mut ui, &app);
    let place = &ui.session.overview_ui.place;
    assert_eq!(place.anchor, None, "esc drops the selection");
    assert_eq!(
        ui.key_mode(&app),
        crate::KeyMode::Normal,
        "esc leaves VISUAL"
    );
    walked_to("kiwi", &mut ui, &app);
    assert_eq!(keys("0mivy", &mut ui), copied("kiwi"));
    assert_eq!(
        keys("0mavy", &mut ui),
        copied("kiwi  "),
        "the value and its blanks"
    );
    walked_to("The dock is done.", &mut ui, &app);
    let whole = said(&keys("maiy", &mut ui));
    assert!(whole.starts_with("The dock is done.\nsummed up"), "{whole}");
    let inside = said(&keys("miiy", &mut ui));
    assert!(
        inside.starts_with("summed up"),
        "mi leaves the head out: {inside}"
    );
}

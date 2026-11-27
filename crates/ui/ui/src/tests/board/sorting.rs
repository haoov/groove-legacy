//! The lists' headers sort and their edges drag, as the Kubernetes list's do.

use super::*;
use crate::tests::{drag_at, pressed, release};
use crate::views::board::{items, label};

fn titles(app: &AppState, ui: &Ui) -> Vec<String> {
    items(app, ui)
        .iter()
        .map(|one| one.title().to_string())
        .collect()
}

/// A click on the header of column `at` of the list shown.
fn sort_by(app: &AppState, ui: &mut Ui, at: usize) {
    let (_, hits) = render(app, ui, window());
    let header = hits.rect_of(&Target::BoardSort(at)).expect("the header");
    click(header, ui, app, &hits);
}

#[test]
fn every_header_sorts_its_list_a_second_click_turns_it_and_a_third_lets_it_go() {
    let app = filled();
    for list in List::ALL {
        let mut ui = on(list);
        let columns = (0..).take_while(|at| label(list, *at).is_some());
        for at in columns {
            sort_by(&app, &mut ui, at);
            assert_eq!(ui.board.sort(), Some((at, false)), "{list:?} {at}");
            sort_by(&app, &mut ui, at);
            assert_eq!(ui.board.sort(), Some((at, true)), "{list:?} {at}");
            sort_by(&app, &mut ui, at);
            assert_eq!(ui.board.sort(), None, "{list:?} {at}");
        }
    }
    let mut ui = on(List::Next);
    let by_title = ["waiting one", "waiting three", "waiting two"];
    sort_by(&app, &mut ui, 1);
    assert_eq!(titles(&app, &ui), by_title);
    sort_by(&app, &mut ui, 1);
    let turned: Vec<&str> = by_title.iter().rev().copied().collect();
    assert_eq!(titles(&app, &ui), turned);
    let mut ui = on(List::Review);
    sort_by(&app, &mut ui, 4);
    let youngest = ["fix(forge): read the checks", "feat: a thing"];
    assert_eq!(titles(&app, &ui), youngest, "an age by its value");
    sort_by(&app, &mut ui, 4);
    assert_eq!(
        titles(&app, &ui),
        ["feat: a thing", "fix(forge): read the checks"]
    );
}

#[test]
fn a_header_s_edge_drags_its_column_s_width_kept_while_switching_lists() {
    let app = filled();
    let mut ui = on(List::Live);
    let (_, hits) = render(&app, &ui, window());
    let edge = hits
        .rect_of(&Target::BoardEdge(2))
        .expect("the repos' edge");
    let header = hits
        .rect_of(&Target::BoardSort(2))
        .expect("the repos' header");
    let (x, y) = (edge.x + 1.0, edge.y + 1.0);
    pressed(x, y, &mut ui, &app, &hits);
    drag_at(x + 40.0, y, &mut ui, &app, &hits);
    release(&mut ui, &app, &hits);
    let wide = ui
        .board
        .widths
        .get(&List::Live)
        .and_then(|one| one.get("repos"));
    let moved = header.w + 40.0;
    assert!(
        wide.is_some_and(|wide| (wide - moved).abs() < 0.01),
        "{wide:?}"
    );
    assert!(ui.board.open, "the drag keeps the panel");
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert!(!ui.board.widths.contains_key(&List::Next), "kept per list");
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    press(Key::Tab, Modifiers::default(), &mut ui, &app);
    assert_eq!(ui.board.list, List::Live);
    let (_, hits) = render(&app, &ui, window());
    let after = hits.rect_of(&Target::BoardSort(2)).expect("the header");
    assert!((after.w - moved).abs() < 0.01, "{} drawn {moved}", after.w);
}

#[test]
fn up_next_sorted_by_a_header_is_not_reordered_until_a_third_click_brings_the_plan_back() {
    let app = filled();
    let mut ui = on(List::Next);
    sort_by(&app, &mut ui, 1);
    press(Key::Down, Modifiers::default(), &mut ui, &app);
    assert!(press(Key::Down, ALT, &mut ui, &app).is_empty(), "alt+↓");
    let (_, hits) = render(&app, &ui, window());
    let row = hits.rect_of(&Target::BoardRow(2)).expect("a third row");
    pressed(row.x + 1.0, row.y + 2.0, &mut ui, &app, &hits);
    assert!(ui.carried().is_none(), "nothing to drag");
    release(&mut ui, &app, &hits);
    sort_by(&app, &mut ui, 1);
    sort_by(&app, &mut ui, 1);
    let plan = ["waiting one", "waiting two", "waiting three"];
    assert_eq!(titles(&app, &ui), plan);
    ui.board.selected = Some(0);
    assert!(
        !press(Key::Down, ALT, &mut ui, &app).is_empty(),
        "the plan moves again"
    );
}

use super::screen::{run, wait};
use crate::Select;

fn text(cells: &[groove_types::ScreenCell]) -> String {
    let line: String = cells.iter().map(|one| one.ch).collect();
    line.trim_end().to_string()
}

#[test]
fn the_lines_kept_above_the_screen_lead_the_column() {
    let (term, rx) = run("for i in 1 2 3 4 5 6; do echo line$i; done", 20, 3);
    wait(&rx);
    let shape = term.shape();
    assert!(shape.above >= 3, "lines went above the screen: {shape:?}");
    let all = term.lines(0..shape.len());
    let said: Vec<String> = all.iter().map(|one| text(one)).collect();
    assert_eq!(
        &said[..6],
        ["line1", "line2", "line3", "line4", "line5", "line6"]
    );
}

#[test]
fn a_selection_counts_its_rows_from_the_oldest_line() {
    let (term, rx) = run("for i in 1 2 3 4 5 6; do echo line$i; done", 20, 3);
    wait(&rx);
    term.select_from((0, 0), Select::Cells);
    term.select_to((4, 0));
    assert_eq!(term.selected().as_deref(), Some("line1"));
    let held = term.shape().selected;
    assert_eq!(held.len(), 1);
    assert_eq!((held[0].row, held[0].from, held[0].to), (0, 0, 5));
}

#[test]
fn the_revision_moves_when_the_lines_do() {
    let (term, rx) = run("sleep 0.2; echo late", 20, 3);
    let before = term.revision();
    wait(&rx);
    assert_ne!(term.revision(), before);
}

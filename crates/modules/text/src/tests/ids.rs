//! Each line keeps its id until its own text or colours change.

use crate::Document;

fn ids(doc: &Document) -> Vec<u64> {
    (0..doc.lines())
        .map(|at| doc.line_id(at).expect("an id"))
        .collect()
}

fn python() -> Document {
    let text: String = (0..20).map(|at| format!("x{at} = {at}\n")).collect();
    Document::new("a.py", &text)
}

#[test]
fn a_keystroke_gives_its_line_alone_a_new_id() {
    let mut doc = python();
    let was = ids(&doc);
    let at = doc.char_of(groove_types::Caret::new(5, 1));
    doc.insert(at, "y");
    let now = ids(&doc);
    let moved: Vec<usize> = (0..now.len()).filter(|at| now[*at] != was[*at]).collect();
    assert_eq!(moved, [5]);
}

#[test]
fn a_new_line_gives_two_ids_and_the_lines_after_keep_theirs() {
    let mut doc = python();
    let was = ids(&doc);
    let at = doc.char_of(groove_types::Caret::new(5, 2));
    doc.insert(at, "\n");
    let now = ids(&doc);
    assert_eq!(now.len(), was.len() + 1);
    assert_eq!(now[..5], was[..5]);
    assert!(!was.contains(&now[5]) && !was.contains(&now[6]));
    assert_eq!(now[7..], was[6..]);
}

#[test]
fn joining_two_lines_gives_one_id_and_the_lines_after_keep_theirs() {
    let mut doc = python();
    let was = ids(&doc);
    let end = doc.char_of(groove_types::Caret::new(5, usize::MAX));
    doc.remove(end..end + 1);
    let now = ids(&doc);
    assert_eq!(now.len(), was.len() - 1);
    assert_eq!(now[..5], was[..5]);
    assert!(!was.contains(&now[5]));
    assert_eq!(now[6..], was[7..]);
}

#[test]
fn a_parse_that_changes_no_colour_gives_no_new_id() {
    let mut doc = python();
    let at = doc.char_of(groove_types::Caret::new(5, 1));
    doc.insert(at, "y");
    let was = ids(&doc);
    doc.reparse();
    assert_eq!(ids(&doc), was);
}

#[test]
fn a_parse_that_opens_a_string_renews_the_lines_it_recolours() {
    let mut doc = Document::new(
        "a.py",
        "x = 1\ns = 1\nx = 2\nx = 3\nt = \"\"\"end\"\"\"\nx = 4\n",
    );
    let at = doc.char_of(groove_types::Caret::new(1, 4));
    doc.insert(at, "\"\"\"");
    let was = ids(&doc);
    doc.reparse();
    let now = ids(&doc);
    assert_eq!(now[0], was[0]);
    assert!(now[2] != was[2] && now[3] != was[3]);
}

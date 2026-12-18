//! Each line keeps its id while it stands; its stamp moves when its own text or colours change.

use crate::Document;

fn ids(doc: &Document) -> Vec<u64> {
    (0..doc.lines())
        .map(|at| doc.line_id(at).expect("an id"))
        .collect()
}

fn stamps(doc: &Document) -> Vec<u64> {
    (0..doc.lines())
        .map(|at| doc.line_stamp(at).expect("a stamp"))
        .collect()
}

fn python() -> Document {
    let text: String = (0..20).map(|at| format!("x{at} = {at}\n")).collect();
    Document::new("a.py", &text)
}

fn moved(was: &[u64], now: &[u64]) -> Vec<usize> {
    (0..now.len()).filter(|at| now[*at] != was[*at]).collect()
}

#[test]
fn a_keystroke_moves_its_line_s_stamp_alone_and_keeps_every_id() {
    let mut doc = python();
    let was = (ids(&doc), stamps(&doc));
    let at = doc.char_of(groove_types::Caret::new(5, 1));
    doc.insert(at, "y");
    assert_eq!(ids(&doc), was.0);
    assert_eq!(moved(&was.1, &stamps(&doc)), [5]);
}

#[test]
fn a_new_line_gives_one_new_id_and_the_lines_after_keep_theirs() {
    let mut doc = python();
    let was = (ids(&doc), stamps(&doc));
    let at = doc.char_of(groove_types::Caret::new(5, 2));
    doc.insert(at, "\n");
    let now = (ids(&doc), stamps(&doc));
    assert_eq!(now.0.len(), was.0.len() + 1);
    assert_eq!(now.0[..6], was.0[..6]);
    assert!(!was.0.contains(&now.0[6]));
    assert_eq!(now.0[7..], was.0[6..]);
    assert_ne!(now.1[5], was.1[5], "the line cut takes a new stamp");
    assert_eq!(now.1[7..], was.1[6..]);
    assert_eq!(doc.line_of(now.0[7]), Some(7));
}

#[test]
fn joining_two_lines_keeps_the_first_id_and_the_lines_after_keep_theirs() {
    let mut doc = python();
    let was = (ids(&doc), stamps(&doc));
    let end = doc.char_of(groove_types::Caret::new(5, usize::MAX));
    doc.remove(end..end + 1);
    let now = (ids(&doc), stamps(&doc));
    assert_eq!(now.0.len(), was.0.len() - 1);
    assert_eq!(now.0[..6], was.0[..6]);
    assert_ne!(now.1[5], was.1[5]);
    assert_eq!(now.0[6..], was.0[7..]);
    assert_eq!(doc.line_of(was.0[6]), None, "the line joined is gone");
}

#[test]
fn a_parse_that_changes_no_colour_moves_no_stamp() {
    let mut doc = python();
    let at = doc.char_of(groove_types::Caret::new(5, 1));
    doc.insert(at, "y");
    let was = stamps(&doc);
    doc.reparse();
    assert_eq!(stamps(&doc), was);
}

#[test]
fn a_parse_that_opens_a_string_moves_the_stamps_of_the_lines_it_recolours() {
    let mut doc = Document::new(
        "a.py",
        "x = 1\ns = 1\nx = 2\nx = 3\nt = \"\"\"end\"\"\"\nx = 4\n",
    );
    let at = doc.char_of(groove_types::Caret::new(1, 4));
    doc.insert(at, "\"\"\"");
    let was = (ids(&doc), stamps(&doc));
    doc.reparse();
    let now = (ids(&doc), stamps(&doc));
    assert_eq!(now.0, was.0);
    assert_eq!(now.1[0], was.1[0]);
    assert!(now.1[2] != was.1[2] && now.1[3] != was.1[3]);
}

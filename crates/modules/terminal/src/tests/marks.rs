use crate::marks::{Mark, Scanner};

#[test]
fn each_mark_is_found_with_the_index_after_its_sequence() {
    let bytes = b"\x1b]133;A\x07$ \x1b]133;B\x07ls\r\n\x1b]133;C\x07a\r\n\x1b]133;D;2\x07";
    let found = Scanner::default().scan(bytes);
    let marks: Vec<&Mark> = found.iter().map(|(_, one)| one).collect();
    assert_eq!(
        marks,
        [
            &Mark::Prompt,
            &Mark::Input,
            &Mark::Output,
            &Mark::Done(Some(2))
        ]
    );
    assert_eq!(found[0].0, 8, "just past the BEL");
}

#[test]
fn a_mark_cut_between_two_reads_is_still_found() {
    let mut scanner = Scanner::default();
    assert!(scanner.scan(b"out\x1b]13").is_empty());
    assert_eq!(scanner.scan(b"3;D;0\x1b\\more"), [(7, Mark::Done(Some(0)))]);
}

#[test]
fn the_folder_comes_from_osc_7_with_its_escapes_undone() {
    let found = Scanner::default().scan(b"\x1b]7;file://box/home/me/my%20dir\x07");
    assert_eq!(found[0].1, Mark::Cwd("/home/me/my dir".into()));
}

#[test]
fn other_sequences_are_no_marks() {
    let found = Scanner::default().scan(b"\x1b]0;title\x07\x1b[31mred\x1b]133;Z\x07");
    assert!(found.is_empty());
}

#[test]
fn the_shell_s_kubeconfig_comes_from_osc_633() {
    let found =
        Scanner::default().scan(b"\x1b]633;P;Kubeconfig=/a:/b\x07\x1b]633;P;Kubeconfig=\x07");
    let marks: Vec<Mark> = found.into_iter().map(|(_, one)| one).collect();
    assert_eq!(
        marks,
        [
            Mark::Kubeconfig("/a:/b".into()),
            Mark::Kubeconfig(String::new())
        ]
    );
}

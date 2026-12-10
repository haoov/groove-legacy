//! Which lines run a full-screen program.

use crate::full_screen;

#[test]
fn a_full_screen_program_is_found_in_any_command_of_the_line() {
    assert_eq!(full_screen("vim src/main.rs"), Some("vim"));
    assert_eq!(full_screen("git log | less"), Some("less"));
    assert_eq!(
        full_screen("cd /tmp && sudo /usr/bin/htop"),
        Some("/usr/bin/htop")
    );
    assert_eq!(full_screen("TERM=xterm env -i top -d 1"), Some("top"));
}

#[test]
fn a_program_that_only_prints_is_not_full_screen() {
    assert_eq!(full_screen("git log --oneline -5"), None);
    assert_eq!(full_screen("echo vim | grep -c less"), None);
    assert_eq!(full_screen("kubectl get pods -n pricing"), None);
    assert_eq!(full_screen(""), None);
}

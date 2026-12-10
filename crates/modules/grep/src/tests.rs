#[test]
fn every_file_the_ignore_rules_leave_is_listed_from_the_root() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("src/deep")).unwrap();
    std::fs::create_dir_all(root.join("target")).unwrap();
    std::fs::create_dir_all(root.join(".git")).unwrap();
    std::fs::write(root.join(".gitignore"), "target\n").unwrap();
    std::fs::write(root.join("src/one.rs"), "one\n").unwrap();
    std::fs::write(root.join("src/deep/two.rs"), "two\n").unwrap();
    std::fs::write(root.join("target/built"), "no\n").unwrap();
    std::fs::write(root.join(".git/HEAD"), "no\n").unwrap();

    let found = crate::listed(root, 100);
    assert!(found.contains(&"src/one.rs".to_string()), "{found:?}");
    assert!(found.contains(&"src/deep/two.rs".to_string()), "{found:?}");
    assert!(
        found.contains(&".gitignore".to_string()),
        "hidden files count"
    );
    assert!(
        !found.iter().any(|path| path.starts_with("target")),
        "the ignore rules are kept: {found:?}"
    );
    assert!(
        !found.iter().any(|path| path.starts_with(".git/")),
        "git's own directory is not a file of the worktree: {found:?}"
    );
}

#[test]
fn the_listing_stops_at_the_cap() {
    let dir = tempfile::tempdir().unwrap();
    for at in 0..8 {
        std::fs::write(dir.path().join(format!("file-{at}")), "x\n").unwrap();
    }
    assert_eq!(crate::listed(dir.path(), 3).len(), 3);
}

#[test]
fn a_text_is_found_on_its_lines_case_folded_and_only_in_the_files_named() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("a.rs"), "fn main() {}\nlet Retry = 3;\n").unwrap();
    std::fs::write(root.join("b.md"), "retry later\n").unwrap();

    let mut found = crate::text::searched(root, "retry", &[], 100);
    found.sort_by(|a, b| a.path.cmp(&b.path));
    let at: Vec<_> = found
        .iter()
        .map(|one| (one.path.as_str(), one.line))
        .collect();
    assert_eq!(at, [("a.rs", 2), ("b.md", 1)], "lower case folds");
    assert_eq!(found[0].at, 4..9, "where it stands in the line");

    let kept = crate::text::searched(root, "retry", &["b.md".to_string()], 100);
    assert_eq!(kept.len(), 1, "the file named alone: {kept:?}");
    let exact = crate::text::searched(root, "Retry", &[], 100);
    assert_eq!(exact.len(), 1, "a capital keeps the case: {exact:?}");
}

#[test]
fn a_file_named_out_of_the_worktree_is_never_searched() {
    let (dir, outside) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    std::fs::write(outside.path().join("secret"), "retry\n").unwrap();
    let away = outside.path().join("secret").display().to_string();
    let climbs = format!(
        "../{}/secret",
        outside.path().file_name().unwrap().to_string_lossy()
    );
    let found = crate::text::searched(dir.path(), "retry", &[away, climbs], 100);
    assert!(found.is_empty(), "{found:?}");
}

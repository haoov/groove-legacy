//! The Diff's sidebar while a commit is shown.

use super::*;
use crate::tests::sidebar_ui;
use groove_types::Timestamp;

#[test]
fn no_mode_stands_while_a_commit_is_shown() {
    let one = groove_types::CommitEntry {
        sha: "abc12340000000000000000000000000000000".into(),
        short_sha: "abc1234".into(),
        message: "feat: one".into(),
        author: "T".into(),
        at: Timestamp::new(0),
        is_base: false,
    };
    let mut app = with_files(&["src/lib.rs"]);
    app.workspace.commit = Some(one);
    let mut ui = sidebar_ui();
    ui.settle(&app);
    let (_, hits) = view(&app, &ui, window(), &mut Fonts::embedded());
    let gone = Target::Against(groove_types::DiffMode::Working);
    assert!(hits.rect_of(&gone).is_none(), "{gone:?} is not offered");
    assert!(
        hits.rect_of(&Target::File("src/lib.rs".into())).is_some(),
        "the files it changed"
    );
}

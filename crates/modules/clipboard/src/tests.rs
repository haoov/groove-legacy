//! A clipboard of our own: what is written reads back, across clones.

#[tokio::test]
async fn what_is_written_to_a_clipboard_of_our_own_reads_back() {
    let clipboard = crate::Clipboard::memory();
    assert_eq!(clipboard.read().await, None, "nothing has been copied");
    clipboard.write("fn one() {}").await.expect("written");
    assert_eq!(clipboard.read().await.as_deref(), Some("fn one() {}"));
    clipboard.write("something else").await.expect("written");
    assert_eq!(clipboard.read().await.as_deref(), Some("something else"));
}

#[tokio::test]
async fn a_clipboard_is_shared_by_its_clones() {
    let clipboard = crate::Clipboard::memory();
    let writer = clipboard.clone();
    tokio::spawn(async move { writer.write("from another task").await.expect("written") })
        .await
        .expect("the task ends");
    assert_eq!(clipboard.read().await.as_deref(), Some("from another task"));
}

//! The agent's words wrapped on the grid keep every character: no line ends cut.

use groove_gfx::Fonts;
use groove_types::chat::Heard;

use super::{chat_ui, talking};
use crate::tests::{all_texts, metrics};

/// The texts drawn with the agent saying `said`, the window at each of `widths`.
fn drawn_at(said: &str, widths: impl Iterator<Item = u32>) -> Vec<String> {
    let app = talking(vec![Heard::You("go".into()), Heard::Said(said.into())]);
    let ui = chat_ui();
    let mut fonts = Fonts::embedded();
    let mut texts = Vec::new();
    for w in widths {
        let (frame, _) = crate::view(&app, &ui, metrics(w, 800, 1.0), &mut fonts);
        texts.extend(all_texts(&frame));
    }
    texts
}

#[test]
fn wrapped_words_never_end_cut() {
    let said = "The quick brown fox jumps over the lazy dog, again and again until the line \
        wraps twice or more.\n\n- a list item that runs long enough to wrap on a narrow pane too\n\n\
        > a quoted line that also runs long enough to wrap under its quote mark here\n\n\
        It’s done — the cache → kept, “quoted” words and é accents.";
    let cut: Vec<_> = drawn_at(said, (900..1400).step_by(7))
        .into_iter()
        .filter(|one| one.contains('…'))
        .collect();
    assert!(cut.is_empty(), "{cut:?}");
}

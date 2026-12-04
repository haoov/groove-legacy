//! Text broken into lines that fit a width.

use groove_gfx::TextStyle;

use crate::base::ctx::{App, Ctx};

/// The text as lines that fit `width`, broken at spaces and at its own newlines; a word
/// wider than `width` broken between characters.
pub fn wrapped<A: App>(
    ctx: &mut Ctx<'_, A>,
    text: &str,
    style: &TextStyle,
    width: f32,
) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut x = 0.0;
    let pieces: Vec<&str> = words(text)
        .into_iter()
        .flat_map(|word| pieces(ctx, word, style, width))
        .collect();
    for word in pieces {
        let full = x > 0.0 && x + ctx.measure(word.trim_end(), style) > width;
        if word == "\n" || full {
            lines.push(String::new());
            x = 0.0;
        }
        if word == "\n" || (x == 0.0 && word.trim().is_empty()) {
            continue;
        }
        x += ctx.measure(word, style);
        if let Some(line) = lines.last_mut() {
            line.push_str(word);
        }
    }
    for line in &mut lines {
        line.truncate(line.trim_end().len());
    }
    lines
}

/// `word` cut into pieces no wider than `width`, each at least one character.
fn pieces<'t, A: App>(
    ctx: &mut Ctx<'_, A>,
    word: &'t str,
    style: &TextStyle,
    width: f32,
) -> Vec<&'t str> {
    if word == "\n" || ctx.measure(word.trim_end(), style) <= width {
        return vec![word];
    }
    let mut out = Vec::new();
    let (mut from, mut last) = (0, 0);
    for (at, one) in word.char_indices() {
        let end = at + one.len_utf8();
        if last > from && ctx.measure(&word[from..end], style) > width {
            out.push(&word[from..last]);
            from = last;
        }
        last = end;
    }
    out.push(&word[from..]);
    out
}

/// How many lines `wrapped` breaks the text into, as an earlier frame counted them when one did.
pub fn rows<A: App>(ctx: &mut Ctx<'_, A>, text: &str, style: &TextStyle, width: f32) -> usize {
    if let Some(rows) = ctx.kept_rows(text, style, width) {
        return rows;
    }
    let rows = wrapped(ctx, text, style, width).len();
    ctx.keep_rows(text, style, width, rows);
    rows
}

/// The text cut after each space, a line break its own word.
pub(crate) fn words(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut from = 0;
    for (at, one) in text.char_indices() {
        if one == '\n' {
            out.extend((from < at).then(|| &text[from..at]));
            out.push("\n");
            from = at + 1;
        } else if one == ' ' {
            out.push(&text[from..=at]);
            from = at + 1;
        }
    }
    out.extend((from < text.len()).then(|| &text[from..]));
    out
}

use groove_gfx::{Color, Edges, Rect, TextStyle};

use crate::base::ctx::{App, Ctx};
use crate::base::mark::Mark;
use crate::shape::{after_mark, leading};
use crate::text::{elide, lit_row, row};

/// One line of a list: a text at an indent, and a second text at a fixed offset.
pub struct Row<'a, T> {
    pub indent: f32,
    pub text: &'a str,
    pub style: TextStyle,
    /// A text against the right edge, a shortcut beside its action.
    pub end: Option<(&'a str, TextStyle)>,
    /// The end text is a chord, each of its keys drawn in a hairline box.
    pub keyed: bool,
    pub background: Option<Color>,
    /// A mark before the text and its rotation, in `tint` or the text's own colour.
    pub mark: Option<(Mark, u8)>,
    pub tint: Option<Color>,
    /// What a click on the row means.
    pub target: Option<T>,
    /// Characters of the text drawn in that style, such as what a query matched.
    pub lit: Option<(&'a [std::ops::Range<usize>], TextStyle)>,
}

impl<'a, T> Row<'a, T> {
    pub fn new(indent: f32, text: &'a str, style: TextStyle) -> Self {
        Self {
            indent,
            text,
            style,
            end: None,
            keyed: false,
            background: None,
            mark: None,
            tint: None,
            target: None,
            lit: None,
        }
    }

    /// What a click on this row acts on.
    pub fn target(mut self, target: T) -> Self {
        self.target = Some(target);
        self
    }

    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = Some((mark, 0));
        self
    }

    pub fn tint(mut self, color: Color) -> Self {
        self.tint = Some(color);
        self
    }

    pub fn lit(mut self, ranges: &'a [std::ops::Range<usize>], style: TextStyle) -> Self {
        self.lit = Some((ranges, style));
        self
    }

    pub fn end(mut self, text: &'a str, style: TextStyle) -> Self {
        self.end = Some((text, style));
        self
    }

    /// A chord against the right edge, `alt+shift+p`, each key in its own box.
    pub fn keys(mut self, chord: &'a str, style: TextStyle) -> Self {
        self.end = Some((chord, style));
        self.keyed = true;
        self
    }
}

/// Rows from the top of `rect`, the selected one on a ground; returns the y under the last.
pub fn list<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    rows: &[Row<'_, A::Target>],
    selected: Option<usize>,
) -> f32 {
    let height = ctx.tokens.row;
    let mut y = rect.y;
    for (i, item) in rows.iter().enumerate() {
        let line = Rect::new(rect.x, y, rect.w, height);
        if let Some(color) = item.background {
            ctx.quad(line, color);
        }
        if selected == Some(i) {
            crate::widgets::glass_chosen(ctx, line);
        }
        if let Some(target) = &item.target {
            crate::widgets::glass_hoverable(ctx, line, target.clone());
        }
        drawn(ctx, line, item);
        y += height;
    }
    y
}

/// Rows on glass, each ground square and see-through, edge to edge; returns the y under the last.
pub fn glass_list<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    rows: &[Row<'_, A::Target>],
    selected: Option<usize>,
) -> f32 {
    let height = ctx.tokens.glass_row;
    let mut y = rect.y;
    for (i, item) in rows.iter().enumerate() {
        let line = Rect::new(rect.x, y, rect.w, height);
        let row = match &item.target {
            Some(target) => {
                crate::widgets::flat_row(ctx, line, target.clone(), selected == Some(i))
            }
            None => line.pad(Edges::across(ctx.tokens.sm, ctx.tokens.sm)),
        };
        drawn(ctx, row, item);
        y += height;
    }
    y
}

fn drawn<A: App>(ctx: &mut Ctx<'_, A>, line: Rect, item: &Row<'_, A::Target>) {
    let mut indent = item.indent;
    if let Some((mark, turn)) = item.mark {
        let full = leading(ctx, line, line.x + indent);
        ctx.icon(full, mark, turn, item.tint.unwrap_or(item.style.color));
        indent = after_mark(ctx, indent);
    }
    let right = match item.keyed {
        true => keyed(ctx, line, item.end),
        false => ended(ctx, line, item.end),
    };
    let start = line.x + indent;
    let text = elide(ctx, item.text, &item.style, (right - start).max(0.0));
    texted(ctx, (line, indent), &text, item);
}

/// The row's end text against its right edge; returns where the rest must stop.
fn ended<A: App>(ctx: &mut Ctx<'_, A>, line: Rect, end: Option<(&str, TextStyle)>) -> f32 {
    let edge = line.right() - ctx.tokens.md;
    let Some((text, style)) = end else {
        return edge;
    };
    let wide = ctx.measure(text, &style);
    let at = Rect::new(edge - wide, line.y, wide, line.h);
    row(ctx, at, 0.0, text, style);
    edge - wide - ctx.tokens.md
}

/// The row's chord against its right edge, one hairline box a key; returns where the rest must stop.
fn keyed<A: App>(ctx: &mut Ctx<'_, A>, line: Rect, end: Option<(&str, TextStyle)>) -> f32 {
    let edge = line.right() - ctx.tokens.md;
    let Some((chord, style)) = end else {
        return edge;
    };
    let (xs, tall) = (ctx.tokens.xs, ctx.tokens.row - ctx.tokens.sm);
    let mut room = Rect::new(line.x, line.y, edge - line.x, line.h);
    for key in chord.split(['+', ' ']).filter(|one| !one.is_empty()).rev() {
        let said = match key {
            "shift" => "⇧".to_string(),
            other => other.to_uppercase(),
        };
        let wide = (ctx.measure(&said, &style) + xs * 2.0).max(tall);
        let slot = crate::shape::from_right(&mut room, wide, xs);
        let boxed = crate::shape::band(slot, (slot.h - tall) / 2.0, tall);
        ctx.ring(
            boxed,
            ctx.styles.line(),
            ctx.tokens.round,
            ctx.tokens.hairline,
        );
        let inner = ctx.measure(&said, &style);
        row(ctx, boxed, (boxed.w - inner) / 2.0, &said, style);
    }
    room.right() - ctx.tokens.sm
}

/// The row's text, its lit characters kept where the cut leaves them.
fn texted<T>(ctx: &mut Ctx<'_, impl App>, at: (Rect, f32), text: &str, item: &Row<'_, T>) {
    let Some((ranges, lit)) = item.lit else {
        return row(ctx, at.0, at.1, text, item.style);
    };
    let whole = text.chars().count() - usize::from(text != item.text);
    let kept: Vec<_> = ranges.iter().filter(|r| r.end <= whole).cloned().collect();
    lit_row(ctx, at, text, item.style, (&kept, lit));
}

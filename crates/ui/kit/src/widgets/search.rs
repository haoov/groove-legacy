//! A search field: its glass, what is typed with the caret while the keys are in it, or its hint.

use groove_gfx::{Edges, Rect, TextStyle};

use crate::base::ctx::{App, Ctx};
use crate::base::mark::Mark;
use crate::base::style::Role;
use crate::grid::width;
use crate::shape::square;
use crate::text::row;
use crate::widgets::{caret_bar, text_band};

/// What a field holds: its text, the caret after `before`, the characters selected.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Typing<'a> {
    pub text: &'a str,
    pub before: String,
    pub selected: Option<(usize, usize)>,
}

impl Typing<'_> {
    /// The caret's cell and the selected cells, from the text's first.
    pub fn cells(&self) -> (usize, Option<(usize, usize)>) {
        let cells = |at: usize| width(&self.text.chars().take(at).collect::<String>());
        let selected = self.selected.map(|(from, to)| (cells(from), cells(to)));
        (width(&self.before), selected)
    }
}

pub struct Search<'a, T> {
    pub field: Typing<'a>,
    pub target: T,
    pub typing: bool,
    pub hint: &'a str,
    pub code: bool,
    /// Whether the glass is drawn; its room is kept either way.
    pub glass: bool,
    /// The glass's and the hint's role, and the typed text's while the keys are elsewhere.
    pub quiet: Role,
    pub rest: Role,
}

impl<'a, T: Clone + PartialEq> Search<'a, T> {
    pub fn new(field: Typing<'a>, target: T, typing: bool) -> Self {
        Self {
            field,
            target,
            typing,
            hint: "",
            code: false,
            glass: true,
            quiet: Role::Ghost,
            rest: Role::Text,
        }
    }

    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = hint;
        self
    }

    pub fn code(mut self) -> Self {
        self.code = true;
        self
    }

    pub fn glass(mut self, glass: bool) -> Self {
        self.glass = glass;
        self
    }

    /// The glass, the hint and the text at rest all in `role`.
    pub fn faint(mut self, role: Role) -> Self {
        self.quiet = role;
        self.rest = role;
        self
    }

    /// The field across `line`, the whole line its target; returns the room right of the text.
    pub fn draw<A: App<Target = T>>(self, ctx: &mut Ctx<'_, A>, line: Rect) -> Rect {
        ctx.hit(line, self.target.clone());
        let size = ctx.tokens.icon;
        let mut room = line.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
        let glass = square(room.take_left(size), size);
        room.take_left(ctx.tokens.sm);
        if self.glass {
            let role = if self.typing { Role::Text } else { self.quiet };
            ctx.icon(glass, Mark::Search, 0, ctx.styles.color(role));
        }
        let (text, role) = match (self.typing, self.field.text.is_empty()) {
            (true, _) => (self.field.text.to_string(), Role::Text),
            (false, true) => (self.hint.to_string(), self.quiet),
            (false, false) => (self.field.text.to_string(), self.rest),
        };
        let style = match self.code {
            true => ctx.styles.code(role),
            false => ctx.styles.body(role),
        };
        if let Some((from, to)) = self.field.selected.filter(|_| self.typing) {
            let head: String = text.chars().take(from).collect();
            let span: String = text.chars().take(to).collect();
            let band = (ctx.measure(&head, &style), ctx.measure(&span, &style));
            let color = ctx.styles.selection();
            text_band(ctx, room, band, color);
        }
        row(ctx, room, 0.0, &text, style);
        if self.typing {
            caret_after(ctx, room, 0.0, &self.field.before, style);
        }
        room.take_left(ctx.measure(&text, &style));
        room
    }
}

/// The caret of a line typed in `style` into `rect`, after `before`.
fn caret_after<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    indent: f32,
    before: &str,
    style: TextStyle,
) {
    let width = ctx.measure(before, &style);
    let span = Rect::new(
        rect.x,
        rect.y + (rect.h - style.size) / 2.0,
        rect.w,
        style.size,
    );
    let color = ctx.styles.color(Role::Accent);
    caret_bar(ctx, rect.x + indent + width, span, color);
}

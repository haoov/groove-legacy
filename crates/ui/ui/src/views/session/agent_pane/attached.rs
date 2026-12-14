//! A terminal's command sent to the agent: read back out of its `shell` fence as a chip of its
//! line, how it ended and how much it printed.

use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::shape::Panel;
use groove_ui_kit::text::Label;

use crate::ctx::Ctx;

use groove_types::{FENCE_CLOSE as CLOSE, FENCE_OPEN as OPEN};

/// A command as the conversation shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Chip {
    pub line: String,
    pub exit: Option<i32>,
    pub lines: usize,
}

/// The commands a message opens with, and the words after them.
pub(crate) fn parsed(text: &str) -> (Vec<Chip>, &str) {
    let mut rest = text;
    let mut chips = Vec::new();
    while let Some(after) = rest.strip_prefix(OPEN) {
        let Some((head, body)) = after.split_once('\n') else {
            break;
        };
        let Some(line) = body.lines().next().and_then(|one| one.strip_prefix("$ ")) else {
            break;
        };
        let Some(end) = body.find(CLOSE) else {
            break;
        };
        let read = |name: &str| attribute(head, name);
        chips.push(Chip {
            line: line.to_string(),
            exit: read("exit").and_then(|one| one.parse().ok()),
            lines: read("lines").and_then(|one| one.parse().ok()).unwrap_or(0),
        });
        rest = body[end + CLOSE.len()..].trim_start_matches('\n');
    }
    (chips, rest)
}

/// `exit=101` in a fence's head.
fn attribute<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    let wanted = format!("{name}=");
    head.split_whitespace()
        .find_map(|one| one.strip_prefix(wanted.as_str()))
}

/// One chip's height, its gap under it included.
pub(crate) fn height(ctx: &Ctx) -> f32 {
    ctx.tokens.row + ctx.tokens.xs
}

/// `$ cargo test  exit 101  40 lines` on the terminal's ground, as wide as it reads.
pub(crate) fn draw(ctx: &mut Ctx, line: Rect, chip: &Chip) -> Rect {
    let (sm, gap) = (ctx.tokens.sm, ctx.tokens.sm);
    let said = format!("$ {}", chip.line);
    let (code, log) = (ctx.styles.code(Role::Text), ctx.styles.log(Role::Ghost));
    let exit = chip.exit.map(|one| format!("exit {one}"));
    let lines = format!("{} lines", chip.lines);
    let mut wide = ctx.measure(&said, &code) + ctx.measure(&lines, &log) + gap + sm * 2.0;
    if let Some(exit) = &exit {
        wide += ctx.measure(exit, &log) + gap;
    }
    let [rect, _] = row_in(line, [Spec::wide(wide.min(line.w)), Spec::fill()]);
    let [rect, _] = column_in(rect, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    let ground = Panel::default().ground(ctx.styles.deep());
    ground.border(ctx.styles.panel_edge()).draw(ctx, rect);
    let mut room = rect.pad(Edges::across(sm, sm));
    Label::new(&said, code).left(ctx, &mut room, gap);
    if let Some(exit) = &exit {
        let role = if chip.exit == Some(0) {
            Role::Ghost
        } else {
            Role::Bad
        };
        Label::new(exit, ctx.styles.log(role)).left(ctx, &mut room, gap);
    }
    Label::new(&lines, log).draw(ctx, room);
    rect
}

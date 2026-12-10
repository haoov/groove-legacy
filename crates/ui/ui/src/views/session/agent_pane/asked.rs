//! What the agent asks, over the prompt: leave to run a tool, or its questions one at a time.

use groove_gfx::{Edges, Rect};
use groove_types::chat::{Permission, Question};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::DETAIL_LINES;
use groove_ui_kit::layout::{Spec, column_in, row_in, stack};
use groove_ui_kit::shape::{Panel, band};
use groove_ui_kit::text::{Label, wrapped};
use groove_ui_kit::widgets::{Button, Depth, Pane, glass_hoverable};

use crate::ctx::Ctx;
use crate::hit::{Answering, Scroller, Target};
use groove_ui_kit::widgets::{answer, cap, keycap};

/// Where the conversation ends: over the card while one asks, else over the prompt.
pub(super) fn ends(ctx: &mut Ctx, asked: Option<(&Permission, usize)>, prompt: Rect) -> f32 {
    match asked {
        Some((one, picked)) => {
            let laid = laid(ctx, one, picked, prompt.w);
            card(ctx, prompt, &laid).y
        }
        None => prompt.y,
    }
}

/// The ask broken to the card's width: the tool's command, or the question and each option
/// over what it means.
#[derive(Default)]
struct Laid {
    detail: Vec<String>,
    question: Vec<String>,
    options: Vec<(Vec<String>, Vec<String>)>,
}

impl Laid {
    /// The rows it takes between the card's head and its answers.
    fn rows(&self) -> usize {
        let options: usize = self
            .options
            .iter()
            .map(|(one, two)| one.len() + two.len())
            .sum();
        self.detail.len().min(DETAIL_LINES) + self.question.len() + options
    }
}

fn laid(ctx: &mut Ctx, asked: &Permission, picked: usize, width: f32) -> Laid {
    let md = ctx.tokens.md;
    let inner = width - md * 2.0;
    let Some(question) = asked.questions.get(picked) else {
        let detail = asked.detail.as_deref().unwrap_or_default();
        let style = ctx.styles.code(Role::Text);
        return Laid {
            detail: wrapped(ctx, detail, &style, inner - md * 2.0),
            ..Laid::default()
        };
    };
    let beside = inner - ctx.tokens.lg * 2.0 - ctx.tokens.sm;
    let (label, body, small) = (
        ctx.styles.label(Role::Text),
        ctx.styles.body(Role::Text),
        ctx.styles.small(Role::Faint),
    );
    let options = question.options.iter().enumerate().map(|(at, option)| {
        let about = question.described.get(at).map_or("", String::as_str);
        let about = match about.is_empty() {
            true => Vec::new(),
            false => wrapped(ctx, about, &small, beside),
        };
        (wrapped(ctx, option, &body, beside), about)
    });
    let options = options.collect();
    Laid {
        question: wrapped(ctx, &question.question, &label, inner),
        options,
        ..Laid::default()
    }
}

/// The card standing just over the prompt, as wide as it.
fn card(ctx: &Ctx, prompt: Rect, laid: &Laid) -> Rect {
    let (row, sm, md) = (ctx.tokens.row, ctx.tokens.sm, ctx.tokens.md);
    let tall = row * (laid.rows() as f32 + 2.0) + md * 2.0 + sm;
    band(prompt, -(sm + tall), tall)
}

/// The first ask, its question `picked` stands on, over the prompt; its command scrolled down `scrolled`.
pub(super) fn draw(
    ctx: &mut Ctx,
    (asked, picked, scrolled): (&Permission, usize, f32),
    (prompt, place): (Rect, &str),
) {
    let laid = laid(ctx, asked, picked, prompt.w);
    let card = card(ctx, prompt, &laid);
    Pane::new().depth(Depth::Floating).draw(ctx, card);
    let ring = Panel::default().border(ctx.styles.band_edge(Role::Attention));
    ring.draw(ctx, card);
    let [top, room] = column_in(card, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    Panel::default()
        .ground(ctx.styles.band_tint(Role::Attention))
        .draw(ctx, top);
    let mut top = top.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let room = room.pad(Edges::all(ctx.tokens.md));
    match asked.questions.get(picked) {
        Some(question) => {
            let of = format!("question {} of {}", picked + 1, asked.questions.len());
            cap(ctx, &mut top, &of, Role::Attention);
            Label::new(&question.header, ctx.styles.log(Role::Ghost)).draw(ctx, top);
            asking(ctx, room, (question, &laid), (&asked.id, picked));
        }
        None => {
            let title = format!("{} asks leave", named(&asked.tool));
            cap(ctx, &mut top, &title, Role::Attention);
            Label::new(place, ctx.styles.log(Role::Ghost)).draw(ctx, top);
            leave(ctx, room, (&asked.id, &laid.detail), scrolled);
        }
    }
}

/// What the tool runs in a sunk box, then Refuse and Allow on their keys.
fn leave(ctx: &mut Ctx, room: Rect, (id, detail): (&str, &[String]), scrolled: f32) {
    let (row, sm) = (ctx.tokens.row, ctx.tokens.sm);
    let [command, _, mut acts] = column_in(room, [Spec::fill(), Spec::tall(sm), Spec::tall(row)]);
    let sunk = Panel::default().ground(ctx.styles.deep());
    sunk.border(ctx.styles.panel_edge()).draw(ctx, command);
    ctx.hit(command, Target::AskedCommand(id.to_string()));
    let inside = command.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let (row, style) = (ctx.tokens.row, ctx.styles.code(Role::Text));
    let at = (Scroller::Asked, scrolled);
    crate::offsets::listed(
        ctx,
        inside,
        at,
        detail,
        |_| row,
        |ctx, line, text| {
            Label::new(text, style).draw(ctx, line);
        },
    );
    let allow = Target::Answer(id.to_string(), Answering::Allow);
    answer(
        ctx,
        &mut acts,
        ("Allow", "ENTER"),
        (allow, Some(Role::Attention)),
    );
    let refuse = Target::Answer(id.to_string(), Answering::Refuse);
    answer(ctx, &mut acts, ("Refuse", "ESC"), (refuse, None));
}

/// How a run of lines is set.
#[derive(Clone, Copy)]
enum Set {
    Question,
    Option,
    About,
}

/// Each of `texts` on its own row from the top of `room`; the room under them.
fn lines(ctx: &mut Ctx, room: Rect, texts: &[String], set: Set) -> Rect {
    let style = match set {
        Set::Question => ctx.styles.label(Role::Text),
        Set::Option => ctx.styles.body(Role::Text),
        Set::About => ctx.styles.small(Role::Faint),
    };
    let (rows, rest) = stack(room, &vec![Spec::tall(ctx.tokens.row); texts.len()]);
    for (text, line) in texts.iter().zip(rows) {
        Label::new(text, style).draw(ctx, line);
    }
    rest
}

/// The question, its options each on its digit with what it means, then how to answer.
fn asking(
    ctx: &mut Ctx,
    room: Rect,
    (question, laid): (&Question, &Laid),
    (id, picked): (&str, usize),
) {
    let room = lines(ctx, room, &laid.question, Set::Question);
    let (row, sm, lg) = (ctx.tokens.row, ctx.tokens.sm, ctx.tokens.lg);
    let [mut room, _, mut acts] = column_in(room, [Spec::fill(), Spec::tall(sm), Spec::tall(row)]);
    for (at, (option, (said, about))) in question.options.iter().zip(&laid.options).enumerate() {
        let tall = row * (said.len() + about.len()) as f32;
        let [block, rest] = column_in(room, [Spec::tall(tall), Spec::fill()]);
        room = rest;
        let target = Target::Answer(id.to_string(), Answering::Pick(option.clone()));
        glass_hoverable(ctx, block, target);
        let [digit, block] = row_in(block, [Spec::wide(lg * 2.0 + sm), Spec::fill()]);
        let [digit, _] = column_in(digit, [Spec::tall(row), Spec::fill()]);
        let [mut digit, _] = row_in(digit, [Spec::wide(lg * 2.0), Spec::fill()]);
        keycap(ctx, &mut digit, &(at + 1).to_string());
        let block = lines(ctx, block, said, Set::Option);
        lines(ctx, block, about, Set::About);
    }
    if picked > 0 {
        let back = Button::new(
            "Back",
            Target::Answer(id.to_string(), Answering::Back),
            Role::Text,
            ctx.styles.hover(),
        );
        back.edged(ctx.styles.line())
            .squared()
            .right(ctx, &mut acts, ctx.tokens.md);
    }
    Label::new("A digit picks.", ctx.styles.small(Role::Faint)).draw(ctx, acts);
}

/// An MCP tool by its server and its own name.
fn named(tool: &str) -> String {
    match tool.strip_prefix("mcp__") {
        Some(rest) => rest.replacen("__", " · ", 1).replace('_', " "),
        None => tool.to_string(),
    }
}

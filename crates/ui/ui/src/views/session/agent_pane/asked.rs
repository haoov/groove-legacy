//! What the agent asks, over the prompt: leave to run a tool, or its questions one at a time.

use groove_gfx::{Edges, Rect};
use groove_types::chat::{Permission, Question};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{Panel, band, from_bottom, from_left, from_top};
use groove_ui_kit::text::{Label, wrapped};
use groove_ui_kit::widgets::{Button, Depth, Pane, glass_hoverable};

use crate::ctx::Ctx;
use crate::hit::{Answering, Target};
use groove_ui_kit::widgets::{cap, keycap};

/// The most lines of a tool's command the card shows.
const DETAIL_LINES: usize = 12;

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
        self.detail.len() + self.question.len() + options
    }
}

fn laid(ctx: &mut Ctx, asked: &Permission, picked: usize, width: f32) -> Laid {
    let md = ctx.tokens.md;
    let inner = width - md * 2.0;
    let Some(question) = asked.questions.get(picked) else {
        let detail = asked.detail.as_deref().unwrap_or_default();
        let style = ctx.styles.code(Role::Text);
        let mut lines = wrapped(ctx, detail, &style, inner - md * 2.0);
        if lines.len() > DETAIL_LINES {
            let more = lines.len() - DETAIL_LINES + 1;
            lines.truncate(DETAIL_LINES - 1);
            lines.push(format!("… {more} more lines"));
        }
        return Laid {
            detail: lines,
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

/// The first ask, its question `picked` stands on, over the prompt.
pub(super) fn draw(
    ctx: &mut Ctx,
    asked: &Permission,
    picked: usize,
    (prompt, place): (Rect, &str),
) {
    let laid = laid(ctx, asked, picked, prompt.w);
    let card = card(ctx, prompt, &laid);
    Pane::new().depth(Depth::Floating).draw(ctx, card);
    let ring = Panel::default().border(ctx.styles.band_edge(Role::Attention));
    ring.draw(ctx, card);
    let mut room = card;
    let top = from_top(&mut room, ctx.tokens.row, 0.0);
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
            asking(ctx, room, (question, &laid), picked);
        }
        None => {
            let title = format!("{} asks leave", named(&asked.tool));
            cap(ctx, &mut top, &title, Role::Attention);
            Label::new(place, ctx.styles.log(Role::Ghost)).draw(ctx, top);
            leave(ctx, room, &laid.detail);
        }
    }
}

/// What the tool runs in a sunk box, then Refuse and Allow on their keys.
fn leave(ctx: &mut Ctx, mut room: Rect, detail: &[String]) {
    let mut acts = from_bottom(&mut room, ctx.tokens.row, ctx.tokens.sm);
    let command = room;
    let sunk = Panel::default().ground(ctx.styles.deep());
    sunk.border(ctx.styles.panel_edge()).draw(ctx, command);
    let mut inside = command.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    lines(ctx, &mut inside, detail, Set::Code);
    answer(ctx, &mut acts, ("Allow", "ENTER"), (Answering::Allow, true));
    answer(
        ctx,
        &mut acts,
        ("Refuse", "ESC"),
        (Answering::Refuse, false),
    );
}

fn answer(ctx: &mut Ctx, room: &mut Rect, words: (&str, &str), (said, first): (Answering, bool)) {
    groove_ui_kit::widgets::answer(ctx, room, words, (Target::Answer(said), first));
}

/// How a run of lines is set.
#[derive(Clone, Copy)]
enum Set {
    Code,
    Question,
    Option,
    About,
}

/// Each of `texts` on its own row, taken from the top of `room`.
fn lines(ctx: &mut Ctx, room: &mut Rect, texts: &[String], set: Set) {
    let style = match set {
        Set::Code => ctx.styles.code(Role::Text),
        Set::Question => ctx.styles.label(Role::Text),
        Set::Option => ctx.styles.body(Role::Text),
        Set::About => ctx.styles.small(Role::Faint),
    };
    for text in texts {
        let line = from_top(room, ctx.tokens.row, 0.0);
        Label::new(text, style).draw(ctx, line);
    }
}

/// The question, its options each on its digit with what it means, then how to answer.
fn asking(ctx: &mut Ctx, mut room: Rect, (question, laid): (&Question, &Laid), picked: usize) {
    lines(ctx, &mut room, &laid.question, Set::Question);
    let mut acts = from_bottom(&mut room, ctx.tokens.row, ctx.tokens.sm);
    let indent = ctx.tokens.lg * 2.0 + ctx.tokens.sm;
    for (at, (option, (said, about))) in question.options.iter().zip(&laid.options).enumerate() {
        let tall = ctx.tokens.row * (said.len() + about.len()) as f32;
        let mut block = from_top(&mut room, tall, 0.0);
        let target = Target::Answer(Answering::Pick(option.clone()));
        glass_hoverable(ctx, block, target);
        let mut digit = from_left(&mut block, indent, 0.0);
        let mut digit = from_top(&mut digit, ctx.tokens.row, 0.0);
        let mut digit = from_left(&mut digit, ctx.tokens.lg * 2.0, 0.0);
        keycap(ctx, &mut digit, &(at + 1).to_string());
        lines(ctx, &mut block, said, Set::Option);
        lines(ctx, &mut block, about, Set::About);
    }
    if picked > 0 {
        let back = Button::new(
            "Back",
            Target::Answer(Answering::Back),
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

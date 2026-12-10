//! The MR's activity in time order, every item drawn one way: a mark on the line, who did what
//! on what and when, then its body, its replies or its commits.

use groove_controllers::delivery_service::Snapshot;
use groove_gfx::{Edges, Rect};
use groove_types::{Happened, MrEvent, MrThread, Timestamp};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, row_in};
use groove_ui_kit::markdown::{height as prose_height, prose};
use groove_ui_kit::shape::{Panel, band, square, strip};
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::flat_row;

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::Noting;

mod acts;
mod head;
mod thread;

pub(super) use acts::{icons, typing, typing_height};

use thread::Answer;

use head::{Head, head, resolved};

/// What the activity shows: all of it, its threads, or its pushes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Shown {
    #[default]
    All,
    Threads,
    Commits,
}

pub(super) enum Item<'a> {
    Thread(&'a MrThread),
    Event(&'a MrEvent),
}

/// What stands under an item's head; the texts are Markdown.
enum Part {
    Text(String),
    Reply(Answer),
    /// The user's own first note, being written again.
    Editing,
    Commit(String, String),
    Acts(Vec<(&'static str, super::MrAct)>),
    Typing,
}

/// Every thread and event, oldest first.
pub(super) fn items(read: &Snapshot) -> Vec<Item<'_>> {
    let threads = read.threads.iter().map(Item::Thread);
    let mut out: Vec<Item> = threads.chain(read.events.iter().map(Item::Event)).collect();
    out.sort_by_key(at);
    out
}

/// Whether `shown` keeps the item.
pub(super) fn kept(item: &Item, shown: Shown) -> bool {
    match (shown, item) {
        (Shown::All, _) | (Shown::Threads, Item::Thread(_)) => true,
        (Shown::Commits, Item::Event(one)) => {
            matches!(one.what, Happened::Pushed(_) | Happened::Rebased(_))
        }
        _ => false,
    }
}

/// Whether a thread still waits on someone.
pub(super) fn open(item: &Item) -> bool {
    matches!(item, Item::Thread(one) if !resolved(one) && resolvable(one))
}

fn resolvable(thread: &MrThread) -> bool {
    thread.notes.first().is_some_and(|one| one.resolvable)
}

fn at(item: &Item) -> Timestamp {
    match item {
        Item::Thread(one) => one.notes.first().map(|n| n.created_at).unwrap_or_default(),
        Item::Event(one) => one.at,
    }
}

fn parts(item: &Item, noting: Option<&Noting>) -> Vec<Part> {
    match item {
        Item::Thread(one) => thread::threaded(one, noting),
        Item::Event(MrEvent {
            what: Happened::Pushed(commits),
            ..
        }) => commits
            .iter()
            .map(|one| Part::Commit(one.sha.clone(), one.subject.clone()))
            .collect(),
        Item::Event(_) => Vec::new(),
    }
}

/// How tall the item stands `wide` across.
pub(super) fn height(ctx: &mut Ctx, (item, noting): (&Item, Option<&Noting>), wide: f32) -> f32 {
    let (row, line, sm, md) = (
        ctx.tokens.row,
        ctx.tokens.line,
        ctx.tokens.sm,
        ctx.tokens.md,
    );
    let inner = wide - gutter(ctx);
    let mut tall = headed_height(ctx, item, inner) + sm * 2.0;
    for part in parts(item, noting) {
        tall += match part {
            Part::Acts(_) => sm + line,
            Part::Typing | Part::Editing => sm + typed(ctx, noting),
            Part::Text(text) => prose_height(ctx, &text, inner, Role::Muted),
            Part::Reply(one) if one.editing => sm + row + sm + typed(ctx, noting),
            Part::Reply(one) => sm + row + prose_height(ctx, &one.body, inner - md, Role::Muted),
            Part::Commit(..) => line,
        };
    }
    tall
}

/// How tall the box being typed stands.
fn typed(ctx: &Ctx, noting: Option<&Noting>) -> f32 {
    noting.map_or(0.0, |one| acts::typing_height(ctx, one))
}

/// The head's height: a row, or more where its words wrap.
fn headed_height(ctx: &mut Ctx, item: &Item, inner: f32) -> f32 {
    let row = ctx.tokens.row;
    match worded(&head(item)) {
        Some(text) => {
            let room = inner - when_width(ctx, item);
            row.max(prose_height(ctx, &text, room, Role::Faint))
        }
        None => row,
    }
}

/// The head as one Markdown line, where it names no target: `**who** what happened`.
fn worded(head: &Head) -> Option<String> {
    let plain = head.target.is_none() && head.own.is_none() && !head.thread;
    plain.then(|| format!("**{}** {}", head.who, head.verb))
}

/// How wide the time at the head's right stands, its gap included.
fn when_width(ctx: &mut Ctx, item: &Item) -> f32 {
    let when = ago(at(item).age_at(ctx.now));
    Label::new(&when, ctx.styles.log(Role::Ghost)).width(ctx) + ctx.tokens.sm
}

/// Where an item's text starts: past the line and its mark.
fn gutter(ctx: &Ctx) -> f32 {
    ctx.tokens.lg + ctx.tokens.sm
}

/// The item in `rect`; `visible` is what of the card shows, for its prose.
pub(super) fn draw(
    ctx: &mut Ctx,
    (rect, visible): (Rect, Rect),
    (item, noting): (&Item, Option<&Noting>),
) {
    let sm = ctx.tokens.sm;
    rule(ctx, strip(rect, sm, ctx.tokens.hairline));
    let head = head(item);
    let room = rect.pad(Edges::xy(0.0, sm));
    let tall = headed_height(ctx, item, room.w - gutter(ctx));
    let [line, room] = column_in(room, [Spec::tall(tall), Spec::fill()]);
    let first = band(line, 0.0, ctx.tokens.row);
    let mark = square(strip(first, sm - ctx.tokens.xs, sm), sm);
    Panel::default()
        .ground(ctx.styles.color(head.role))
        .draw(ctx, mark);
    let left = Edges {
        left: gutter(ctx),
        ..Edges::all(0.0)
    };
    headed(ctx, (line.pad(left), visible), item, &head);
    let role = if head.dim { Role::Ghost } else { Role::Muted };
    bodied(
        ctx,
        (room.pad(left), visible),
        (parts(item, noting), noting),
        role,
    );
}

/// `who verb target`, the time at the right; without a target, Markdown that wraps, as a
/// forge's own words are.
fn headed(ctx: &mut Ctx, (line, visible): (Rect, Rect), item: &Item, head: &Head) {
    let fade = |role| if head.dim { Role::Ghost } else { role };
    let when = ago(at(item).age_at(ctx.now));
    let mut first = band(line, 0.0, ctx.tokens.row);
    Label::new(&when, ctx.styles.log(Role::Ghost)).right(ctx, &mut first, ctx.tokens.sm);
    if let Some(text) = worded(head) {
        let link = |url: &str| Target::Link(url.to_string());
        let room = line.pad(Edges {
            right: when_width(ctx, item),
            ..Edges::all(0.0)
        });
        prose(ctx, (room, visible), &text, fade(Role::Faint), link);
        return;
    }
    let (mut line, sm) = (first, ctx.tokens.sm);
    Label::new(&head.who, ctx.styles.label(fade(Role::Text))).left(ctx, &mut line, sm);
    Label::new(&head.verb, ctx.styles.body(fade(Role::Faint))).left(ctx, &mut line, sm);
    if let Some(target) = &head.target {
        Label::new(target, ctx.styles.log(fade(Role::Working))).left(ctx, &mut line, sm);
    }
    if let Some((thread, note)) = &head.own {
        acts::owned(ctx, &mut line, (thread, note));
    }
}

fn bodied(
    ctx: &mut Ctx,
    (mut room, visible): (Rect, Rect),
    (parts, noting): (Vec<Part>, Option<&Noting>),
    role: Role,
) {
    let link = |url: &str| Target::Link(url.to_string());
    for part in parts {
        match part {
            Part::Acts(acts) => {
                let (sm, line) = (ctx.tokens.sm, ctx.tokens.line);
                let [_, line, rest] =
                    column_in(room, [Spec::tall(sm), Spec::tall(line), Spec::fill()]);
                acts::buttons(ctx, line, &acts);
                room = rest;
            }
            Part::Typing | Part::Editing => {
                let Some(draft) = noting else { continue };
                let (sm, tall) = (ctx.tokens.sm, acts::typing_height(ctx, draft));
                let [_, typing, rest] =
                    column_in(room, [Spec::tall(sm), Spec::tall(tall), Spec::fill()]);
                acts::typing(ctx, typing, draft);
                room = rest;
            }
            Part::Text(text) => {
                let tall = prose(ctx, (room, visible), &text, role, link);
                [_, room] = column_in(room, [Spec::tall(tall), Spec::fill()]);
            }
            Part::Reply(one) => room = thread::replied(ctx, (room, visible), (&one, noting), role),
            Part::Commit(sha, subject) => {
                let [line, rest] = column_in(room, [Spec::tall(ctx.tokens.line), Spec::fill()]);
                room = rest;
                let line = flat_row(ctx, line, Target::Commit(sha.clone()), false);
                let near = ctx.tokens.aside_near;
                let [mut first, line] = row_in(line, [Spec::wide(near), Spec::fill()]);
                Label::new(&sha, ctx.styles.log(Role::Ghost)).left(ctx, &mut first, 0.0);
                Label::new(&subject, ctx.styles.body(role)).draw(ctx, line);
            }
        }
    }
}

/// A hairline as tall as `strip`.
fn rule(ctx: &mut Ctx, strip: Rect) {
    Panel::default()
        .ground(ctx.styles.panel_edge())
        .draw(ctx, strip);
}

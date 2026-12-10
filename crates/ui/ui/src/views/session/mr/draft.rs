//! The review the agent drafted on someone else's MR: the verdict to pick, what it says, each
//! finding on its line, then the one review posted.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::{Edges, Rect};
use groove_types::{ReviewDraft, ReviewVerdict};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::markdown::{height as prose_height, prose};
use groove_ui_kit::shape::{Panel, top_rule};
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::{Button, Side, Tab, cap, tab_group};
use groove_ui_kit::widgets::{Origin, Pane};

use super::MrAct;
use super::activity::{icons, typing, typing_height};
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::{Drafted, Noting};

const VERDICTS: [(&str, ReviewVerdict); 3] = [
    ("APPROVE", ReviewVerdict::Approve),
    ("COMMENT", ReviewVerdict::Comment),
    ("REQUEST CHANGES", ReviewVerdict::RequestChanges),
];

/// Whether the card stands: over someone else's MR, or wherever a draft is.
pub(super) fn stands(app: &AppState, read: &Snapshot) -> bool {
    !read.details.mine || super::draft_of(app).is_some()
}

/// How tall the card stands `wide` across.
pub(super) fn height(
    ctx: &mut Ctx,
    draft: Option<&ReviewDraft>,
    noting: Option<&Noting>,
    wide: f32,
) -> f32 {
    let (bar, row, sm, md) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.sm, ctx.tokens.md);
    let Some(draft) = draft else {
        return bar + row + md * 2.0;
    };
    let inner = wide - md * 2.0;
    let says = said(ctx, (&draft.says, Drafted::Says), noting, inner);
    let mut tall = bar + md + row + md + row + says + md + row;
    for (at, one) in draft.findings.iter().enumerate() {
        let body = shown(&one.body);
        tall += sm * 2.0 + row + said(ctx, (body, Drafted::Finding(at)), noting, inner);
    }
    tall + md + row + md
}

/// What a finding's box shows: its words once its label is taken off.
fn shown(body: &str) -> &str {
    groove_types::labelled(body).map_or(body, |one| one.rest.trim_start())
}

/// How tall one part stands: its words in their box, or the box they are written again in.
fn said(ctx: &mut Ctx, (text, part): (&str, Drafted), noting: Option<&Noting>, wide: f32) -> f32 {
    match noting.filter(|one| one.drafted == Some(part)) {
        Some(draft) => typing_height(ctx, draft),
        None => {
            let inner = wide - ctx.tokens.sm * 2.0;
            prose_height(ctx, text, inner, Role::Text).max(ctx.tokens.line) + ctx.tokens.sm * 2.0
        }
    }
}

pub(super) fn draw(
    ctx: &mut Ctx,
    (area, rect): (Rect, Rect),
    (draft, noting): (Option<&ReviewDraft>, Option<&Noting>),
) {
    let paned = Pane::new()
        .origin(Origin::Agent)
        .headed(true)
        .draw(ctx, rect);
    headed(ctx, paned.head.unwrap_or_default(), draft);
    let room = paned.room.pad(Edges::all(ctx.tokens.md));
    let (row, md) = (ctx.tokens.row, ctx.tokens.md);
    let Some(draft) = draft else {
        let [line, _] = column_in(room, [Spec::tall(row), Spec::fill()]);
        let ask = "No review drafted yet: REVIEW asks the agent for one.";
        Label::new(ask, ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
    };
    let heads = [
        Spec::tall(row),
        Spec::tall(md),
        Spec::tall(row),
        Spec::fill(),
    ];
    let [verdict, _, mut line, room] = column_in(room, heads);
    verdicts(ctx, verdict, draft);
    cap(ctx, &mut line, "says", Role::Ghost);
    pencil(ctx, &mut line, Drafted::Says);
    let room = part(ctx, (room, area), (&draft.says, Drafted::Says), noting);
    let capped = [Spec::tall(md), Spec::tall(row), Spec::fill()];
    let [_, mut line, mut room] = column_in(room, capped);
    let findings = format!("findings · {}", draft.findings.len());
    cap(ctx, &mut line, &findings, Role::Ghost);
    for (at, one) in draft.findings.iter().enumerate() {
        room = found(ctx, (room, area), (at, one), noting);
    }
    let [_, line, _] = column_in(room, [Spec::tall(md), Spec::tall(row), Spec::fill()]);
    posted(ctx, line);
}

/// The pencil that writes a part again, from the left of `line`.
fn pencil(ctx: &mut Ctx, line: &mut Rect, part: Drafted) {
    let hover = ctx.styles.glass_hover();
    let edit = Target::MrAct(MrAct::Redraft(part));
    Button::icon(Mark::Edit, 0, edit, Role::Faint)
        .hover(hover)
        .left(ctx, line, 0.0);
}

/// One finding: ruled off, its label in its colour, its line, its pencil and cross, its words.
fn found(
    ctx: &mut Ctx,
    (room, area): (Rect, Rect),
    (at, one): (usize, &groove_types::Finding),
    noting: Option<&Noting>,
) -> Rect {
    let (sm, row) = (ctx.tokens.sm, ctx.tokens.row);
    let [_, ruled] = column_in(room, [Spec::tall(sm), Spec::fill()]);
    top_rule(ctx, ruled, ctx.styles.panel_edge());
    let [_, mut line, room] = column_in(ruled, [Spec::tall(sm), Spec::tall(row), Spec::fill()]);
    if let Some(said) = groove_types::labelled(&one.body) {
        let label = groove_types::Labelled::prefix(said.label, &said.decorations);
        let style = ctx.styles.label(crate::components::label_role(said.label));
        let label = label.trim_end().trim_end_matches(':');
        Label::new(label, style).left(ctx, &mut line, ctx.tokens.md);
    }
    let place = format!("{}:{}", one.path, one.line);
    Label::new(&place, ctx.styles.log(Role::Working)).left(ctx, &mut line, ctx.tokens.sm);
    let edit = MrAct::Redraft(Drafted::Finding(at));
    icons(ctx, &mut line, [edit, MrAct::DropFinding(at)]);
    let hover = ctx.styles.glass_hover();
    let show = Target::MrAct(MrAct::ShowAt(one.path.clone(), one.line));
    Button::new("Show", show, Role::Muted, hover)
        .flat()
        .hover(hover)
        .right(ctx, &mut line, 0.0);
    let words = (shown(&one.body), Drafted::Finding(at));
    part(ctx, (room, area), words, noting)
}

/// How many findings go with it, and the button that posts it.
fn posted(ctx: &mut Ctx, mut line: Rect) {
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Attention),
        ctx.styles.band_edge(Role::Attention),
    );
    let post = Target::MrAct(MrAct::Post);
    Button::new("POST THE REVIEW", post, Role::Attention, tint)
        .edged(edge)
        .right(ctx, &mut line, 0.0);
}

/// `YOUR REVIEW`, when the agent drafted it, and the button that asks it again.
fn headed(ctx: &mut Ctx, top: Rect, draft: Option<&ReviewDraft>) {
    let mut room = top.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let (tint, edge) = (
        ctx.styles.band_tint(Role::Accent),
        ctx.styles.band_edge(Role::Accent),
    );
    let label = if draft.is_some() {
        "REVIEW AGAIN"
    } else {
        "REVIEW"
    };
    let again = Target::MrAct(MrAct::Review);
    Button::new(label, again, Role::Accent, tint)
        .edged(edge)
        .right(ctx, &mut room, ctx.tokens.sm);
    cap(ctx, &mut room, "your review", Role::Accent);
    if let Some(draft) = draft {
        let when = format!(
            "drafted by the agent · {} · not posted",
            ago(draft.written_at.age_at(ctx.now))
        );
        Label::new(&when, ctx.styles.log(Role::Ghost)).draw(ctx, room);
    }
}

/// The verdict's chips.
fn verdicts(ctx: &mut Ctx, mut line: Rect, draft: &ReviewDraft) {
    let tabs = VERDICTS
        .into_iter()
        .map(|(label, one)| {
            Tab::new(
                label,
                Target::MrAct(MrAct::Verdict(one)),
                one == draft.verdict,
            )
        })
        .collect();
    tab_group(ctx, &mut line, tabs, (Side::Left, ctx.tokens.sm));
}

/// One part's words in their sunk box, or the box that writes them again; the room under it.
fn part(
    ctx: &mut Ctx,
    (room, area): (Rect, Rect),
    (text, part): (&str, Drafted),
    noting: Option<&Noting>,
) -> Rect {
    if let Some(draft) = noting.filter(|one| one.drafted == Some(part)) {
        let tall = typing_height(ctx, draft);
        let [typed, rest] = column_in(room, [Spec::tall(tall), Spec::fill()]);
        typing(ctx, typed, draft);
        return rest;
    }
    let sm = ctx.tokens.sm;
    let inner = room.w - sm * 2.0;
    let tall = prose_height(ctx, text, inner, Role::Text).max(ctx.tokens.line) + sm * 2.0;
    let [well, rest] = column_in(room, [Spec::tall(tall), Spec::fill()]);
    Panel::default()
        .ground(ctx.styles.well())
        .border(ctx.styles.panel_edge())
        .draw(ctx, well);
    let at = well.pad(Edges::all(sm));
    if text.is_empty() {
        Label::new("Say something…", ctx.styles.body(Role::Faint)).draw(ctx, at);
        return rest;
    }
    let link = |url: &str| Target::Link(url.to_string());
    prose(ctx, (at, area), text, Role::Text, link);
    rest
}

//! The review the agent drafted on someone else's MR: the verdict to pick, what it says, each
//! finding on its line, then the one review posted.

use groove_controllers::AppState;
use groove_controllers::delivery_service::Snapshot;
use groove_gfx::{Edges, Rect};
use groove_types::{ReviewDraft, ReviewVerdict};
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::markdown::{height as prose_height, prose};
use groove_ui_kit::shape::{Panel, from_top, top_rule};
use groove_ui_kit::text::{Label, ago};
use groove_ui_kit::widgets::{Button, Side, Tab, cap, tab_group};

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
    Panel::default()
        .ground(ctx.styles.row_tint(Role::Accent))
        .border(ctx.styles.band_edge(Role::Accent))
        .draw(ctx, rect);
    let mut room = rect;
    headed(ctx, from_top(&mut room, ctx.tokens.bar, 0.0), draft);
    let mut room = room.pad(Edges::all(ctx.tokens.md));
    let Some(draft) = draft else {
        let line = from_top(&mut room, ctx.tokens.row, 0.0);
        let ask = "No review drafted yet: REVIEW asks the agent for one.";
        Label::new(ask, ctx.styles.body(Role::Faint)).draw(ctx, line);
        return;
    };
    verdicts(ctx, from_top(&mut room, ctx.tokens.row, 0.0), draft);
    from_top(&mut room, ctx.tokens.md, 0.0);
    let mut line = from_top(&mut room, ctx.tokens.row, 0.0);
    cap(ctx, &mut line, "says", Role::Ghost);
    pencil(ctx, &mut line, Drafted::Says);
    part(ctx, (&mut room, area), (&draft.says, Drafted::Says), noting);
    from_top(&mut room, ctx.tokens.md, 0.0);
    capped(
        ctx,
        &mut room,
        &format!("findings · {}", draft.findings.len()),
    );
    for (at, one) in draft.findings.iter().enumerate() {
        found(ctx, (&mut room, area), (at, one), noting);
    }
    from_top(&mut room, ctx.tokens.md, 0.0);
    posted(ctx, from_top(&mut room, ctx.tokens.row, 0.0));
}

/// The pencil that writes a part again, from the left of `line`.
fn pencil(ctx: &mut Ctx, line: &mut Rect, part: Drafted) {
    let hover = ctx.styles.glass_hover();
    let edit = Target::MrAct(MrAct::Redraft(part));
    Button::icon(Mark::Edit, 0, edit, Role::Faint)
        .hover(hover)
        .left(ctx, line, 0.0);
}

fn capped(ctx: &mut Ctx, room: &mut Rect, word: &str) {
    let mut line = from_top(room, ctx.tokens.row, 0.0);
    cap(ctx, &mut line, word, Role::Ghost);
}

/// One finding: ruled off, its label in its colour, its line, its pencil and cross, its words.
fn found(
    ctx: &mut Ctx,
    (room, area): (&mut Rect, Rect),
    (at, one): (usize, &groove_types::Finding),
    noting: Option<&Noting>,
) {
    from_top(room, ctx.tokens.sm, 0.0);
    top_rule(ctx, *room, ctx.styles.panel_edge());
    from_top(room, ctx.tokens.sm, 0.0);
    let mut line = from_top(room, ctx.tokens.row, 0.0);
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
    part(ctx, (room, area), words, noting);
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
    Panel::default()
        .ground(ctx.styles.band_tint(Role::Accent))
        .draw(ctx, top);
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

/// One part's words in their sunk box, or the box that writes them again.
fn part(
    ctx: &mut Ctx,
    (room, area): (&mut Rect, Rect),
    (text, part): (&str, Drafted),
    noting: Option<&Noting>,
) {
    if let Some(draft) = noting.filter(|one| one.drafted == Some(part)) {
        let tall = typing_height(ctx, draft);
        return typing(ctx, from_top(room, tall, 0.0), draft);
    }
    let sm = ctx.tokens.sm;
    let inner = room.w - sm * 2.0;
    let tall = prose_height(ctx, text, inner, Role::Text).max(ctx.tokens.line) + sm * 2.0;
    let well = from_top(room, tall, 0.0);
    Panel::default()
        .ground(ctx.styles.well())
        .border(ctx.styles.panel_edge())
        .draw(ctx, well);
    let at = well.pad(Edges::all(sm));
    if text.is_empty() {
        Label::new("Say something…", ctx.styles.body(Role::Faint)).draw(ctx, at);
        return;
    }
    let link = |url: &str| Target::Link(url.to_string());
    prose(ctx, (at, area), text, Role::Text, link);
}

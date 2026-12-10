//! The finder's preview of the hit under the cursor: a file's first lines, a session's resume,
//! a worktree's changed files.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};

use crate::ctx::Ctx;
use crate::finder::{Finder, Hit, Source};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, fitting, row_in};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{changes, glass_chosen, highlighted};

pub(super) fn draw(ctx: &mut Ctx, app: &AppState, finder: &Finder, rect: Rect) {
    let Some(hit) = finder.hits(app).into_iter().nth(finder.selected) else {
        return;
    };
    let (row, sm) = (ctx.tokens.row, ctx.tokens.sm);
    let room = rect.pad(Edges::all(ctx.tokens.md));
    let [mut head, _, room] = column_in(room, [Spec::tall(row), Spec::tall(sm), Spec::fill()]);
    if finder.source == Source::Worktrees {
        let id = groove_types::WorktreeId::new(hit.key.clone());
        let files = app.workspace.files_of(Some(&id));
        let sum = files
            .iter()
            .fold((0, 0), |(a, d), one| (a + one.added, d + one.deleted));
        changes(ctx, &mut head, sum, |ctx, role| ctx.styles.small(role));
    }
    let title = match finder.source {
        Source::Text => &hit.key,
        _ => &hit.label,
    };
    Label::new(title, ctx.styles.label(Role::Text)).draw(ctx, head);
    ctx.clipped(room, |ctx| match finder.source {
        Source::Files | Source::Text => file(ctx, app, &hit, room),
        Source::Commits => commit(ctx, app, &hit, room),
        Source::Kinds => kind(ctx, app, &hit, room),
        Source::Cluster => {}
        Source::Sessions => session(ctx, app, &hit, room),
        Source::Worktrees => worktree(ctx, app, &hit, room),
    });
}

/// Each line as a line, top down, till the room ends.
fn said(ctx: &mut Ctx, room: Rect, lines: &[(String, Role)], code: bool) {
    let (laid, _) = fitting(room, ctx.tokens.line, lines.len());
    for ((text, role), line) in lines.iter().zip(laid) {
        let style = match code {
            true => ctx.styles.code(*role),
            false => ctx.styles.body(*role),
        };
        Label::new(text, style).draw(ctx, line);
    }
}

/// The file's first lines in their syntax colours, each after its number.
fn file(ctx: &mut Ctx, app: &AppState, hit: &Hit, room: Rect) {
    let Some(peeked) = app
        .workspace
        .peeked
        .as_ref()
        .filter(|one| one.path == hit.key)
    else {
        return;
    };
    if peeked.lines.is_empty() {
        return said(ctx, room, &[("Not text.".into(), Role::Faint)], false);
    }
    let (plain, number) = (ctx.styles.code(Role::Text), ctx.styles.code(Role::Ghost));
    let gutter = ctx.measure("0000", &number) + ctx.tokens.md;
    let found = hit.line.map(|one| one as usize);
    let (laid, _) = fitting(room, ctx.tokens.line, peeked.lines.len());
    for (at, (text, line)) in peeked.lines.iter().zip(laid).enumerate() {
        let numbered_as = peeked.from + at + 1;
        if found == Some(numbered_as) {
            glass_chosen(ctx, line);
        }
        let [numbered, line] = row_in(line, [Spec::wide(gutter), Spec::fill()]);
        Label::new(&numbered_as.to_string(), number).draw(ctx, numbered);
        let spans = peeked.spans.get(at).map(Vec::as_slice).unwrap_or_default();
        highlighted(ctx, line, (text, spans), plain);
    }
}

/// The session's PLAN card as the Overview draws it; a closed session says so.
fn session(ctx: &mut Ctx, app: &AppState, hit: &Hit, room: Rect) {
    let open = app
        .session
        .open
        .iter()
        .find(|one| one.session.id.as_str() == hit.key);
    let Some(open) = open else {
        return said(ctx, room, &[("Closed.".into(), Role::Faint)], false);
    };
    use crate::views::session::overview::moded::plan;
    let tall = plan::height(ctx, open, room.w, true);
    let [card, _] = column_in(room, [Spec::tall(tall), Spec::fill()]);
    plan::draw(ctx, open, (None, None), (card, true));
}

/// Its session, then its changed files as the change list shows them, when it is the one in hand.
fn worktree(ctx: &mut Ctx, app: &AppState, hit: &Hit, mut room: Rect) {
    let session = hit
        .session
        .as_ref()
        .and_then(|id| app.session.open.iter().find(|one| &one.session.id == id));
    if let Some(open) = session {
        let (tall, sm) = (ctx.tokens.line, ctx.tokens.sm);
        let line;
        [line, _, room] = column_in(room, [Spec::tall(tall), Spec::tall(sm), Spec::fill()]);
        let said = format!("session \u{b7} {}", open.session.title);
        Label::new(&said, ctx.styles.small(Role::Faint)).draw(ctx, line);
    }
    let id = groove_types::WorktreeId::new(hit.key.clone());
    let files = app.workspace.files_of(Some(&id));
    let (laid, _) = fitting(room, ctx.tokens.row, files.len());
    for (one, mut line) in files.iter().zip(laid) {
        changes(ctx, &mut line, (one.added, one.deleted), |ctx, role| {
            ctx.styles.small(role)
        });
        let role = crate::views::session::files::status_role(one.status);
        let letter = one.status.letter().to_string();
        let [lead, line] = row_in(line, [Spec::wide(ctx.tokens.lg), Spec::fill()]);
        Label::new(&letter, ctx.styles.small(role)).draw(ctx, lead);
        Label::new(&one.path, ctx.styles.body(Role::Text)).draw(ctx, line);
    }
}

/// The commit's subject, who and when, then its body.
fn commit(ctx: &mut Ctx, app: &AppState, hit: &Hit, room: Rect) {
    let Some(one) = app.workspace.logged.iter().find(|one| one.sha == hit.key) else {
        return;
    };
    let age = groove_ui_kit::text::ago(one.at.age_at(ctx.now));
    let mut lines = vec![(
        format!("{} \u{b7} {} \u{b7} {age}", one.short_sha, one.author),
        Role::Faint,
    )];
    let body = one
        .message
        .lines()
        .skip(1)
        .skip_while(|line| line.trim().is_empty());
    lines.extend(body.map(|line| (line.to_string(), Role::Muted)));
    said(ctx, room, &lines, false);
}

/// What discovery says of the kind: its group and version, short names and scope.
fn kind(ctx: &mut Ctx, app: &AppState, hit: &Hit, room: Rect) {
    let open = app.session.selected();
    let Some(kind) = open.and_then(|open| crate::palette::kind_chosen(app, open, &hit.key)) else {
        return;
    };
    let group = if kind.group.is_empty() {
        "core"
    } else {
        kind.group.as_str()
    };
    let scope = if kind.namespaced {
        "namespaced"
    } else {
        "cluster"
    };
    let lines = [
        (format!("group      {group}"), Role::Muted),
        (format!("version    {}", kind.version), Role::Muted),
        (format!("plural     {}", kind.plural), Role::Muted),
        (
            format!("short      {}", kind.short_names.join(", ")),
            Role::Muted,
        ),
        (format!("scope      {scope}"), Role::Muted),
    ];
    said(ctx, room, &lines, true);
}

//! The finder's preview of the hit under the cursor: a file's first lines, a session's resume,
//! a worktree's changed files.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};

use crate::ctx::Ctx;
use crate::finder::{Finder, Hit, Source};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::shape::{from_left, from_top};
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{changes, glass_chosen, highlighted};

pub(super) fn draw(ctx: &mut Ctx, app: &AppState, finder: &Finder, rect: Rect) {
    let Some(hit) = finder.hits(app).into_iter().nth(finder.selected) else {
        return;
    };
    let mut room = rect.pad(Edges::all(ctx.tokens.md));
    let mut head = from_top(&mut room, ctx.tokens.row, ctx.tokens.sm);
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
fn said(ctx: &mut Ctx, room: &mut Rect, lines: &[(String, Role)], code: bool) {
    for (text, role) in lines {
        if room.h < ctx.tokens.line {
            return;
        }
        let line = from_top(room, ctx.tokens.line, 0.0);
        let style = match code {
            true => ctx.styles.code(*role),
            false => ctx.styles.body(*role),
        };
        Label::new(text, style).draw(ctx, line);
    }
}

/// The file's first lines in their syntax colours, each after its number.
fn file(ctx: &mut Ctx, app: &AppState, hit: &Hit, mut room: Rect) {
    let Some(peeked) = app
        .workspace
        .peeked
        .as_ref()
        .filter(|one| one.path == hit.key)
    else {
        return;
    };
    if peeked.lines.is_empty() {
        return said(ctx, &mut room, &[("Not text.".into(), Role::Faint)], false);
    }
    let (plain, number) = (ctx.styles.code(Role::Text), ctx.styles.code(Role::Ghost));
    let gutter = ctx.measure("0000", &number) + ctx.tokens.md;
    let found = hit.line.map(|one| one as usize);
    for (at, text) in peeked.lines.iter().enumerate() {
        if room.h < ctx.tokens.line {
            return;
        }
        let mut line = from_top(&mut room, ctx.tokens.line, 0.0);
        let numbered_as = peeked.from + at + 1;
        if found == Some(numbered_as) {
            glass_chosen(ctx, line);
        }
        let numbered = from_left(&mut line, gutter, 0.0);
        Label::new(&numbered_as.to_string(), number).draw(ctx, numbered);
        let spans = peeked.spans.get(at).map(Vec::as_slice).unwrap_or_default();
        highlighted(ctx, line, (text, spans), plain);
    }
}

/// The session's RESUME card as the Overview draws it; a closed session says so.
fn session(ctx: &mut Ctx, app: &AppState, hit: &Hit, mut room: Rect) {
    let open = app
        .session
        .open
        .iter()
        .find(|one| one.session.id.as_str() == hit.key);
    let Some(open) = open else {
        return said(ctx, &mut room, &[("Closed.".into(), Role::Faint)], false);
    };
    use crate::views::session::overview::moded::resume;
    let tall = resume::height(ctx, open, room.w, true);
    resume::draw(ctx, open, from_top(&mut room, tall, 0.0), true);
}

/// Its session, then its changed files as the change list shows them, when it is the one in hand.
fn worktree(ctx: &mut Ctx, app: &AppState, hit: &Hit, mut room: Rect) {
    let session = hit
        .session
        .as_ref()
        .and_then(|id| app.session.open.iter().find(|one| &one.session.id == id));
    if let Some(open) = session {
        let line = from_top(&mut room, ctx.tokens.line, ctx.tokens.sm);
        let said = format!("session \u{b7} {}", open.session.title);
        Label::new(&said, ctx.styles.small(Role::Faint)).draw(ctx, line);
    }
    let id = groove_types::WorktreeId::new(hit.key.clone());
    for one in app.workspace.files_of(Some(&id)) {
        if room.h < ctx.tokens.row {
            return;
        }
        let mut line = from_top(&mut room, ctx.tokens.row, 0.0);
        changes(ctx, &mut line, (one.added, one.deleted), |ctx, role| {
            ctx.styles.small(role)
        });
        let role = crate::views::session::files::status_role(one.status);
        let letter = one.status.letter().to_string();
        let lead = from_left(&mut line, ctx.tokens.lg, 0.0);
        Label::new(&letter, ctx.styles.small(role)).draw(ctx, lead);
        Label::new(&one.path, ctx.styles.body(Role::Text)).draw(ctx, line);
    }
}

/// The commit's subject, who and when, then its body.
fn commit(ctx: &mut Ctx, app: &AppState, hit: &Hit, mut room: Rect) {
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
    said(ctx, &mut room, &lines, false);
}

/// What discovery says of the kind: its group and version, short names and scope.
fn kind(ctx: &mut Ctx, app: &AppState, hit: &Hit, mut room: Rect) {
    let open = app.session.selected();
    let Some(kind) = open.and_then(|open| crate::palette::kind_chosen(app, open, &hit.key)) else {
        return;
    };
    let group = if kind.group.is_empty() {
        "core"
    } else {
        kind.group.as_str()
    };
    let lines = [
        (format!("group      {group}"), Role::Muted),
        (format!("version    {}", kind.version), Role::Muted),
        (format!("plural     {}", kind.plural), Role::Muted),
        (
            format!("short      {}", kind.short_names.join(", ")),
            Role::Muted,
        ),
        (
            format!(
                "scope      {}",
                if kind.namespaced {
                    "namespaced"
                } else {
                    "cluster"
                }
            ),
            Role::Muted,
        ),
    ];
    said(ctx, &mut room, &lines, true);
}

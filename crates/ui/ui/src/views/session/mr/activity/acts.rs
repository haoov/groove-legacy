//! What a thread offers under it: its buttons, or the reply being typed in their place.

use groove_gfx::{Edges, Rect};
use groove_types::MrThread;
use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, stack};
use groove_ui_kit::shape::Panel;
use groove_ui_kit::widgets::{Button, typed_line};

use super::super::MrAct;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::Noting;

/// The buttons a thread offers: SHOW where it stands on a line, REPLY and RESOLVE where it
/// resolves.
pub(super) fn offered(thread: &MrThread) -> Vec<(&'static str, MrAct)> {
    let Some(first) = thread.notes.first() else {
        return Vec::new();
    };
    let id = || thread.id.clone();
    let mut out = Vec::new();
    if first.position.is_some() {
        out.push(("Show", MrAct::Show(id())));
    }
    if first.resolvable {
        out.push(("Reply", MrAct::Reply(id())));
        out.push(match first.resolved {
            true => ("Reopen", MrAct::Resolve(id(), false)),
            false => ("Resolve", MrAct::Resolve(id(), true)),
        });
    }
    out
}

/// The user's own note's icons after its head's words: a pencil that writes it again, a red
/// cross that takes it away.
pub(super) fn owned(ctx: &mut Ctx, line: &mut Rect, (thread, note): (&str, &str)) {
    let edit = MrAct::Edit(thread.to_string(), note.to_string());
    icons(ctx, line, [edit, MrAct::Delete(note.to_string())]);
}

/// A pencil and a red cross from the left of `line`, acting as `acts` say, lit under the pointer.
pub(crate) fn icons(ctx: &mut Ctx, line: &mut Rect, [edit, drop]: [MrAct; 2]) {
    let hover = ctx.styles.glass_hover();
    for (mark, act, role) in [
        (Mark::Edit, edit, Role::Faint),
        (Mark::Close, drop, Role::Bad),
    ] {
        let button = Button::icon(mark, 0, Target::MrAct(act), role).hover(hover);
        button.left(ctx, line, 0.0);
    }
}

/// A row of small buttons from the left of `line`, lit under the pointer as a Diff thread's are.
pub(super) fn buttons(ctx: &mut Ctx, mut line: Rect, acts: &[(&'static str, MrAct)]) {
    let hover = ctx.styles.glass_hover();
    for (label, act) in acts {
        let target = Target::MrAct(act.clone());
        let button = Button::new(label, target, Role::Muted, hover)
            .flat()
            .hover(hover);
        button.left(ctx, &mut line, 0.0);
    }
}

/// How tall the reply box stands: a line each line typed, a pad around.
pub(crate) fn typing_height(ctx: &Ctx, noting: &Noting) -> f32 {
    noting.buffer.lines().max(1) as f32 * ctx.tokens.line + ctx.tokens.sm * 2.0
}

/// The reply as it is typed, its caret on its line, in a box.
pub(crate) fn typing(ctx: &mut Ctx, rect: Rect, noting: &Noting) {
    Panel::default()
        .ground(ctx.styles.glass_hover())
        .border(ctx.styles.panel_edge())
        .draw(ctx, rect);
    let room = rect.pad(Edges::all(ctx.tokens.sm));
    let caret = noting.buffer.caret();
    let style = ctx.styles.body(groove_ui_kit::base::style::Role::Text);
    let count = noting.buffer.lines().max(1);
    let (lines, _) = stack(room, &vec![Spec::tall(ctx.tokens.line); count]);
    for (at, line) in lines.into_iter().enumerate() {
        let text = noting.buffer.line(at).unwrap_or_default();
        let here = (caret.line == at).then_some(caret.column);
        typed_line(
            ctx,
            line,
            (text.trim_end_matches('\n'), style),
            (here, None),
        );
    }
}

//! The commands run at the prompt, among the conversation at their time: quick ones folded
//! into one line, a failed, long or running one in a block of its own with its last lines.

use std::time::Duration;

use groove_controllers::AppState;
use groove_controllers::shell_service::Run;
use groove_gfx::{Edges, Rect};
use groove_types::Screen;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in};
use groove_ui_kit::shape::top_rule;
use groove_ui_kit::text::{Label, ago, lasted};
use groove_ui_kit::widgets::{Pane, cap, focus_ring, fold, glass_hoverable, screen};

use super::entry::Row;
use super::parts::tinted;
use super::steps::{sunk, sunk_box};
use crate::ctx::Ctx;
use crate::hit::Target;

/// The running command's grid as it stands, from the row its output starts on.
pub(crate) struct Live {
    pub screen: Screen,
    pub from: usize,
    /// It has the keys.
    pub focused: bool,
}

/// The line of the command running in the selected session's bash.
pub(crate) fn running(app: &AppState) -> Option<String> {
    let session = app.session.selected.as_ref()?;
    let terminal = app.shell.bound(session)?.shell.terminal.as_ref()?;
    let last = || terminal.runs().last().map(|one| one.line.clone());
    terminal.running().then(|| last().unwrap_or_default())
}

/// Past this, a command that ended well keeps its own block.
const QUICK: Duration = Duration::from_secs(10);

fn quick(run: &Run) -> bool {
    run.exit == Some(0) && run.took.is_some_and(|one| one < QUICK)
}

fn printed(run: &Run) -> Option<&str> {
    Some(&*run.output).filter(|one| !one.trim().is_empty())
}

/// What opens or folds a run of commands: its first one.
fn key(runs: &[Run]) -> String {
    let first = runs.first();
    first.map_or_else(String::new, |one| {
        format!("ran@{}@{}", one.started.rfc3339(), one.line)
    })
}

/// The conversation's rows with the commands put in at their time; how many rows end it after
/// the agent's last.
pub(crate) fn merged<'a>(
    rows: Vec<Row<'a>>,
    ran: &'a [Run],
    live: Option<&'a Live>,
) -> (Vec<Row<'a>>, usize) {
    let mut out = Vec::with_capacity(rows.len() + ran.len());
    let mut next = 0;
    for row in rows {
        if let Row::Entry { at: Some(at), .. } = row {
            let before = ran[next..].iter().take_while(|one| one.started <= at);
            let upto = next + before.count();
            grouped(&mut out, &ran[next..upto], (false, live));
            next = upto;
        }
        out.push(row);
    }
    let before = out.len();
    grouped(&mut out, &ran[next..], (true, live));
    let after = out.len() - before;
    (out, after)
}

/// Commands back to back: quick ones folded, any other a block; the newest quick one that
/// printed stands alone while nothing follows it.
fn grouped<'a>(out: &mut Vec<Row<'a>>, runs: &'a [Run], (last, live): (bool, Option<&'a Live>)) {
    let mut at = 0;
    while at < runs.len() {
        let count = runs[at..].iter().take_while(|one| quick(one)).count();
        if count == 0 {
            let run = &runs[at];
            out.push(match live.filter(|_| run.exit.is_none()) {
                Some(live) => Row::Live(run, live),
                None => Row::Ran(run),
            });
            at += 1;
            continue;
        }
        let folded = &runs[at..at + count];
        at += count;
        let newest = folded.last().filter(|one| printed(one).is_some());
        match newest.filter(|_| last && at == runs.len()) {
            Some(newest) => {
                let rest = &folded[..folded.len() - 1];
                if !rest.is_empty() {
                    out.push(Row::Fold(rest));
                }
                out.push(Row::Ran(newest));
            }
            None => out.push(Row::Fold(folded)),
        }
    }
}

pub(super) fn height(ctx: &Ctx, run: &Run) -> f32 {
    let output = printed(run).map_or(0.0, |one| sunk(ctx, one));
    ctx.tokens.row + output + ctx.tokens.sm * 2.0
}

/// `YOU RAN` and the line, how it ended and how long it took; its last lines under.
pub(super) fn draw(ctx: &mut Ctx, whole: Rect, run: &Run) {
    let failed = run.exit.is_some_and(|one| one != 0);
    match (run.exit, failed) {
        (None, _) => tinted(ctx, whole, Role::Working),
        (_, true) => tinted(ctx, whole, Role::Bad),
        _ => _ = Pane::new().draw(ctx, whole),
    }
    let room = whole.pad(Edges::xy(ctx.tokens.md, ctx.tokens.sm));
    let [mut head, rest] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    ended(ctx, &mut head, run);
    cap(ctx, &mut head, "you ran", Role::Faint);
    Label::new(&run.line, ctx.styles.code(Role::Text)).draw(ctx, head);
    if let Some(text) = printed(run) {
        sunk_box(ctx, rest, text, failed);
    }
}

/// `exit 101 · 38s` at the right, `running` while it runs.
fn ended(ctx: &mut Ctx, head: &mut Rect, run: &Run) {
    let gap = ctx.tokens.sm;
    if let Some(took) = run.took.filter(|one| !one.is_zero()) {
        Label::new(&lasted(took), ctx.styles.log(Role::Ghost)).right(ctx, head, gap);
    }
    match run.exit {
        None => _ = Label::new("running", ctx.styles.log(Role::Working)).right(ctx, head, gap),
        Some(0) => {}
        Some(code) => {
            let said = format!("exit {code}");
            Label::new(&said, ctx.styles.log(Role::Bad)).right(ctx, head, gap);
        }
    }
}

pub(super) fn fold_height(ctx: &Ctx, runs: &[Run], opened: &[String]) -> f32 {
    let mut tall = ctx.tokens.row;
    if opened.contains(&key(runs)) {
        let each = runs
            .iter()
            .map(|one| ctx.tokens.row + printed(one).map_or(0.0, |text| sunk(ctx, text)));
        tall += each.sum::<f32>();
    }
    tall
}

/// `› YOU RAN 4  git pull · cd crates/ui · ls`, and when; opened, each with what it printed.
pub(super) fn fold_draw(ctx: &mut Ctx, whole: Rect, runs: &[Run], opened: &[String]) {
    let open = opened.contains(&key(runs));
    Pane::new().draw(ctx, whole);
    glass_hoverable(ctx, whole, Target::Commands(key(runs)));
    let room = whole.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let [mut head, mut room] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
    fold(ctx, &mut head, open, Role::Ghost);
    let when = runs.last().map(|one| one.started);
    if let Some(at) = when {
        let said = ago(at.age_at(ctx.now));
        Label::new(&said, ctx.styles.log(Role::Ghost)).right(ctx, &mut head, ctx.tokens.sm);
    }
    cap(
        ctx,
        &mut head,
        &format!("you ran {}", runs.len()),
        Role::Faint,
    );
    let lines: Vec<&str> = runs.iter().map(|one| one.line.as_str()).collect();
    Label::new(&lines.join(" · "), ctx.styles.code(Role::Muted)).draw(ctx, head);
    if !open {
        return;
    }
    for run in runs {
        let line;
        [line, room] = column_in(room, [Spec::tall(ctx.tokens.row), Spec::fill()]);
        top_rule(ctx, line, ctx.styles.panel_edge());
        Label::new(&run.line, ctx.styles.code(Role::Muted)).draw(ctx, line);
        if let Some(text) = printed(run) {
            let box_;
            [box_, room] = column_in(room, [Spec::tall(sunk(ctx, text)), Spec::fill()]);
            sunk_box(
                ctx,
                box_.pad(Edges {
                    bottom: ctx.tokens.xs,
                    ..Edges::all(0.0)
                }),
                text,
                false,
            );
        }
    }
}

/// The rows of the grid the running command has printed on.
fn live_rows(live: &Live) -> usize {
    let cursor = live.screen.cursor.map_or(live.from, |(_, row)| row);
    (cursor + 1).saturating_sub(live.from).max(1)
}

pub(super) fn live_height(ctx: &Ctx, live: &Live) -> f32 {
    let grid = live_rows(live) as f32 * ctx.cell.height;
    ctx.tokens.row + grid + ctx.tokens.sm * 2.0 + ctx.tokens.xs
}

/// The running command as a terminal: its grid from where its output starts.
pub(super) fn live_draw(ctx: &mut Ctx, whole: Rect, (run, live): (&Run, &Live)) {
    tinted(ctx, whole, Role::Working);
    ctx.hit(whole, Target::Running);
    if live.focused {
        focus_ring(ctx, whole);
    }
    let room = whole.pad(Edges::xy(ctx.tokens.md, ctx.tokens.sm));
    let [mut head, _, grid] = column_in(
        room,
        [
            Spec::tall(ctx.tokens.row),
            Spec::tall(ctx.tokens.xs),
            Spec::fill(),
        ],
    );
    ended(ctx, &mut head, run);
    cap(ctx, &mut head, "you ran", Role::Faint);
    Label::new(&run.line, ctx.styles.code(Role::Text)).draw(ctx, head);
    let top = grid.y - live.from as f32 * ctx.cell.height;
    let shown = (&live.screen, live.focused);
    screen(ctx, grid, (grid.x, top), shown);
}

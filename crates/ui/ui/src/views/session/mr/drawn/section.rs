//! `▾ ACTIVITY ──── [ALL] THREADS COMMITS fix`: a section's fold and name, its rule, what it
//! holds at its end, every character on a cell.

use groove_gfx::Rect;
use groove_types::ReviewVerdict;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::text::row;

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::agent_pane::parts::{cell, cells};
use crate::views::session::mr::grid::Section;
use crate::views::session::mr::{ACTIVITY, MR, MrAct, REVIEW, Shown};

/// The verdict's tabs, left to right.
pub(crate) const VERDICTS: [(&str, ReviewVerdict); 3] = [
    ("APPROVE", ReviewVerdict::Approve),
    ("COMMENT", ReviewVerdict::Comment),
    ("REQUEST CHANGES", ReviewVerdict::RequestChanges),
];

/// Characters at the rule's end: their text, their role, what a click on them does.
type Piece = (String, Role, Option<Target>);

pub(super) fn draw(ctx: &mut Ctx, line: Rect, section: Section) {
    let mut end = Vec::new();
    let (key, title, role, open) = match section {
        Section::Mr(read, open) => {
            let state = read.details.state.as_str().to_uppercase();
            end.push((state, Role::Accent, None));
            (MR, format!("MR · {}", read.number), Role::Faint, open)
        }
        Section::Review(draft, open) => {
            if let Some(draft) = draft {
                verdicts(&mut end, draft.verdict);
            }
            (REVIEW, "YOUR REVIEW".to_string(), Role::Accent, open)
        }
        Section::Activity(open, shown, waiting, fix) => {
            chips(&mut end, (shown, waiting));
            if fix {
                let fix = Some(Target::MrAct(MrAct::FixNotes));
                end.push((" ".to_string(), Role::Faint, None));
                end.push(("fix".to_string(), Role::Accent, fix));
            }
            (ACTIVITY, "ACTIVITY".to_string(), Role::Attention, open)
        }
    };
    let fold = if open { "▾" } else { "▸" };
    let head = title.chars().count() + 2;
    put(ctx, line, (0, fold), (Role::Faint, false));
    put(ctx, line, (2, &title), (role, true));
    let named = cells(ctx, line, (0, head));
    ctx.hit(named, Target::CardFold(key.to_string()));
    let cols = (line.w / cell(ctx)).floor() as usize;
    let wide: usize = end.iter().map(|(text, ..)| text.chars().count()).sum();
    let from = cols.saturating_sub(wide);
    let dashes = "─".repeat(from.saturating_sub(head + 2));
    put(ctx, line, (head + 1, &dashes), (fade(role), false));
    let mut at = from;
    for (text, role, target) in end {
        let wide = text.chars().count();
        put(ctx, line, (at, &text), (role, true));
        if let Some(target) = target {
            let on = cells(ctx, line, (at, wide));
            ctx.hit(on, target);
        }
        at += wide;
    }
}

/// `text` on `line` from cell `at`, in the label's weight when `named`.
fn put(ctx: &mut Ctx, line: Rect, (at, text): (usize, &str), (role, named): (Role, bool)) {
    let room = cells(ctx, line, (at, text.chars().count()));
    let style = match named {
        true => ctx.styles.label(role),
        false => ctx.styles.body(role),
    };
    row(ctx, room, 0.0, text, style);
}

/// The rule in the section's colour, quieter than its name.
fn fade(role: Role) -> Role {
    match role {
        Role::Faint => Role::Ghost,
        other => other,
    }
}

/// `[ALL] THREADS · 2  COMMITS`, the one shown in brackets.
fn chips(end: &mut Vec<Piece>, (shown, waiting): (Shown, usize)) {
    let threads = match waiting {
        0 => "THREADS".to_string(),
        count => format!("THREADS · {count}"),
    };
    let chips = [
        ("ALL".to_string(), Shown::All),
        (threads, Shown::Threads),
        ("COMMITS".to_string(), Shown::Commits),
    ];
    for (label, one) in chips {
        tab(end, &label, (one == shown, Target::ActivityShown(one)));
    }
}

/// The verdict's tabs, the one picked in brackets.
fn verdicts(end: &mut Vec<Piece>, picked: ReviewVerdict) {
    for (label, one) in VERDICTS {
        let target = Target::MrAct(MrAct::Verdict(one));
        tab(end, label, (one == picked, target));
    }
}

/// One tab: `[WORD]` when chosen, ` WORD ` otherwise, the whole of it a click.
fn tab(end: &mut Vec<Piece>, label: &str, (chosen, target): (bool, Target)) {
    let (open, close, role) = match chosen {
        true => ("[", "]", Role::Text),
        false => (" ", " ", Role::Faint),
    };
    let hit = Some(target);
    end.push((open.to_string(), Role::Accent, hit.clone()));
    end.push((label.to_string(), role, hit.clone()));
    end.push((close.to_string(), Role::Accent, hit));
}

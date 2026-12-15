//! FORGE's rules: `▾ ACTIVITY ──── [ALL] THREADS COMMITS fix`.

use groove_gfx::Rect;
use groove_types::ReviewVerdict;
use groove_ui_kit::base::style::Role;

use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::rule::{Named, Piece, rule, tab};
use crate::views::session::mr::grid::Section;
use crate::views::session::mr::{ACTIVITY, MR, MrAct, REVIEW, Shown};

/// The verdict's tabs, left to right.
pub(crate) const VERDICTS: [(&str, ReviewVerdict); 3] = [
    ("APPROVE", ReviewVerdict::Approve),
    ("COMMENT", ReviewVerdict::Comment),
    ("REQUEST CHANGES", ReviewVerdict::RequestChanges),
];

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
    let named = Named {
        key,
        title: &title,
        role,
        open,
    };
    rule(ctx, line, named, end);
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

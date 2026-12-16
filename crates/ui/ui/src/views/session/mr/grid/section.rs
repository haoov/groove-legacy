//! FORGE's rules: `▾ ACTIVITY ──── [ALL] THREADS COMMITS fix`, `h` and `l` on their tabs.

use groove_controllers::delivery_service::Snapshot;
use groove_types::{ReviewDraft, ReviewVerdict};
use groove_ui_kit::base::style::Role;

use super::Out;
use crate::hit::Target;
use crate::views::grid::rule::{Named, ruled as rule, tabbed};
use crate::views::grid::{Row, Span};
use crate::views::session::mr::activity::SHOWN;
use crate::views::session::mr::{ACTIVITY, MR, MrAct, REVIEW, Shown};

/// The verdict's tabs, left to right.
const VERDICTS: [(&str, ReviewVerdict); 3] = [
    ("APPROVE", ReviewVerdict::Approve),
    ("COMMENT", ReviewVerdict::Comment),
    ("REQUEST CHANGES", ReviewVerdict::RequestChanges),
];

/// A section's rule.
#[derive(Clone, Copy)]
pub(crate) enum Section<'a> {
    Mr(&'a Snapshot, bool),
    Review(Option<&'a ReviewDraft>, bool),
    /// Open, what it shows, how many threads wait, whether FIX stands.
    Activity(bool, Shown, usize, bool),
}

pub(super) fn ruled<'a>(out: &Out<'a, '_>, section: Section<'a>) -> Row<'a> {
    let mut end = Vec::new();
    let (key, title, role, open) = match section {
        Section::Mr(read, open) => {
            let state = read.details.state.as_str().to_uppercase();
            end.push(Span::named(state, Role::Accent));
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
                end.push(Span::gap(1));
                end.push(Span::named("fix", Role::Accent).on(Target::MrAct(MrAct::FixNotes)));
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
    let mut row = rule(named, end, (out.seen.cols, out.head));
    row.sides = sides(section);
    row
}

/// `[ALL] THREADS · 2  COMMITS`, the one shown in brackets.
fn chips(end: &mut Vec<Span>, (shown, waiting): (Shown, usize)) {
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
        tabbed(end, label, (one == shown, Target::ActivityShown(one)));
    }
}

/// The verdict's tabs, the one picked in brackets.
fn verdicts(end: &mut Vec<Span>, picked: ReviewVerdict) {
    for (label, one) in VERDICTS {
        let target = Target::MrAct(MrAct::Verdict(one));
        tabbed(end, label.to_string(), (one == picked, target));
    }
}

/// The tabs beside the one chosen, held at either end.
fn sides(section: Section) -> Option<[Target; 2]> {
    let beside = |at: usize, last: usize| [at.saturating_sub(1), (at + 1).min(last)];
    match section {
        Section::Activity(_, shown, ..) => {
            let at = SHOWN.iter().position(|one| *one == shown)?;
            Some(beside(at, SHOWN.len() - 1).map(|one| Target::ActivityShown(SHOWN[one])))
        }
        Section::Review(Some(draft), _) => {
            let at = VERDICTS.iter().position(|(_, one)| *one == draft.verdict)?;
            let verdict = |one: usize| Target::MrAct(MrAct::Verdict(VERDICTS[one].1));
            Some(beside(at, VERDICTS.len() - 1).map(verdict))
        }
        _ => None,
    }
}

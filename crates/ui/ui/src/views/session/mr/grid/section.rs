//! FORGE's rules: `▾ ACTIVITY ──── [ALL] THREADS COMMITS fix`, `h` and `l` on their tabs.

use groove_controllers::delivery_service::Snapshot;
use groove_types::{ReviewDraft, ReviewVerdict};
use groove_ui_kit::base::style::Role;

use super::Out;
use crate::hit::Target;
use crate::views::grid::{Fold, Row, Span};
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
    let fold = match section {
        Section::Mr(read, open) => {
            let state = read.details.state.as_str().to_uppercase();
            let title = format!("MR · {}", read.number);
            Fold::card(title, Role::Faint, (MR, open)).ended(vec![Span::named(state, Role::Accent)])
        }
        Section::Review(draft, open) => {
            let fold = Fold::card("YOUR REVIEW".to_string(), Role::Accent, (REVIEW, open));
            match draft {
                Some(draft) => fold.tabs(verdicts(draft.verdict)),
                None => fold,
            }
        }
        Section::Activity(open, shown, waiting, fix) => {
            let title = "ACTIVITY".to_string();
            let mut fold = Fold::card(title, Role::Attention, (ACTIVITY, open));
            fold = fold.tabs(chips(shown, waiting));
            if fix {
                fold.end.push(Span::gap(1));
                let fixes = Target::MrAct(MrAct::FixNotes);
                fold.end.push(Span::named("fix", Role::Accent).on(fixes));
            }
            fold
        }
    };
    fold.head(out.seen.cols)
}

/// `ALL`, `THREADS · 2`, `COMMITS`, the one shown chosen.
fn chips(shown: Shown, waiting: usize) -> Vec<(String, bool, Target)> {
    let threads = match waiting {
        0 => "THREADS".to_string(),
        count => format!("THREADS · {count}"),
    };
    let labels = ["ALL".to_string(), threads, "COMMITS".to_string()];
    let tab = |(label, one): (String, &Shown)| (label, *one == shown, Target::ActivityShown(*one));
    labels.into_iter().zip(SHOWN.iter()).map(tab).collect()
}

/// The verdict's tabs, the one picked chosen.
fn verdicts(picked: ReviewVerdict) -> Vec<(String, bool, Target)> {
    let tab = |(label, one): &(&str, ReviewVerdict)| {
        let target = Target::MrAct(MrAct::Verdict(*one));
        (label.to_string(), *one == picked, target)
    };
    VERDICTS.iter().map(tab).collect()
}

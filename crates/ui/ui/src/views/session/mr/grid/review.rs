//! The review the agent drafted on someone else's MR: its verdict on the rule, what it says,
//! each finding down the gutter, then the keys that post it.

use groove_types::{Finding, ReviewDraft};
use groove_ui_kit::base::style::Role;

use super::{INSET, Line, MARK, Out, Owner, Section};
use crate::views::session::Drafted;

/// The rule, when it was drafted and what it says, up to its findings.
pub(super) fn head<'a>(out: &mut Out<'a, '_>, (draft, open): (Option<&'a ReviewDraft>, bool)) {
    let owner = Owner::Section;
    out.push(Line::Section(Section::Review(draft, open)), owner, false);
    let draft = match (open, draft) {
        (true, Some(draft)) => draft,
        (true, None) => {
            let none = "No review drafted yet.".to_string();
            out.push(Line::Words(none, Role::Faint), owner, false);
            out.push(Line::Acts, Owner::Review(None), false);
            return out.push(Line::Blank, Owner::Nothing, false);
        }
        (false, _) => return out.push(Line::Blank, Owner::Nothing, false),
    };
    out.push(Line::Drafted(draft.written_at), owner, false);
    out.push(Line::Blank, owner, false);
    out.push(Line::Sub("SAYS".into()), Owner::Says, false);
    part(out, (&draft.says, Drafted::Says), Owner::Says);
    out.push(Line::Acts, Owner::Says, false);
    out.push(Line::Blank, Owner::Says, false);
    let count = format!("FINDINGS · {}", draft.findings.len());
    out.push(Line::Sub(count), owner, false);
}

/// A finding on its line, its words, its keys.
pub(super) fn finding<'a>(out: &mut Out<'a, '_>, (at, one): (usize, &'a Finding)) {
    let owner = Owner::Finding(at, one);
    out.push(Line::Finding(one), owner, false);
    part(out, (shown(&one.body), Drafted::Finding(at)), owner);
    out.push(Line::Acts, owner, true);
    out.push(Line::Blank, Owner::Nothing, true);
}

/// A part's words, or the box that writes them again.
fn part<'a>(out: &mut Out<'a, '_>, (text, part): (&str, Drafted), owner: Owner<'a>) {
    let inset = match part {
        Drafted::Says => INSET,
        Drafted::Finding(_) => INSET + MARK,
    };
    match out.noting().filter(|one| one.drafted == Some(part)) {
        Some(noting) => out.typing(noting, inset, owner),
        None if text.trim().is_empty() => {
            let empty = Line::Words("Say something…".into(), Role::Faint);
            out.push(empty, owner, inset > INSET);
        }
        None => out.prose(text, (Role::Text, inset), owner),
    }
}

/// What a finding shows: its words once its label is taken off.
fn shown(body: &str) -> &str {
    groove_types::labelled(body).map_or(body, |one| one.rest.trim_start())
}

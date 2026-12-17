//! The review the agent drafted on someone else's MR: its verdict on the rule, what it says,
//! each finding down the gutter, then the keys that post it.

use groove_types::{Finding, ReviewDraft};
use groove_ui_kit::base::style::Role;

use super::section::{Section, ruled};
use super::{INSET, MARK, Out, Owner, head, lead};
use crate::views::grid::{Row, Since, Span};
use crate::views::session::Drafted;

/// The rule, when it was drafted and what it says, up to its findings.
pub(super) fn head<'a>(out: &mut Out<'a, '_>, (draft, open): (Option<&'a ReviewDraft>, bool)) {
    let owner = Owner::Section;
    let row = ruled(out, Section::Review(draft, open));
    out.push(row);
    let draft = match (open, draft) {
        (true, Some(draft)) => draft,
        (true, None) => {
            out.words("No review drafted yet.", (Role::Faint, INSET), owner);
            out.keys(Owner::Review(None), false);
            return out.blank(false);
        }
        (false, _) => return out.blank(false),
    };
    let mut row = lead(false);
    row.to(INSET)
        .push(Span::thin("drafted by the agent · ", Role::Ghost));
    row.push(Span::since(Since::Ago(draft.written_at), Role::Ghost));
    row.push(Span::thin(" · not posted", Role::Ghost));
    out.put(row, owner);
    out.blank(false);
    sub(out, "SAYS".to_string(), Owner::Says);
    part(out, (&draft.says, Drafted::Says), Owner::Says);
    out.keys(Owner::Says, false);
    out.put(lead(false), Owner::Says);
    sub(out, format!("FINDINGS · {}", draft.findings.len()), owner);
}

/// A finding on its line, its words, its keys.
pub(super) fn finding<'a>(out: &mut Out<'a, '_>, (at, one): (usize, &'a Finding)) {
    let owner = Owner::Finding(at, one);
    out.put(head::finding(one), owner);
    part(out, (shown(&one.body), Drafted::Finding(at)), owner);
    out.keys(owner, true);
    out.blank(true);
}

fn sub<'a>(out: &mut Out<'a, '_>, text: String, owner: Owner<'a>) {
    let mut row = Row::blank();
    row.to(INSET).push(Span::named(text, Role::Ghost));
    out.put(row, owner);
}

/// A part's words, or the box that writes them again.
fn part<'a>(out: &mut Out<'a, '_>, (text, part): (&str, Drafted), owner: Owner<'a>) {
    let inset = match part {
        Drafted::Says => INSET,
        Drafted::Finding(_) => INSET + MARK,
    };
    match out.seen.noting.filter(|one| one.drafted == Some(part)) {
        Some(noting) => out.typing(noting, inset, owner),
        None if text.trim().is_empty() => out.words("Say something…", (Role::Faint, inset), owner),
        None => out.prose(text, (Role::Text, inset), owner),
    }
}

/// What a finding shows: its words once its label is taken off.
fn shown(body: &str) -> &str {
    groove_types::labelled(body).map_or(body, |one| one.rest.trim_start())
}

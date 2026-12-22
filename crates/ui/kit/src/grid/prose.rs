//! A row of Markdown as spans on the grid: its bullet, its words, its links a click each.

use crate::base::mark::Mark;
use crate::base::style::Role;
use crate::markdown::Row as Prose;
use crate::markdown::parse::Bullet;

use super::row::{Face, Ground, Row, Span};
use super::{Aim, Said};

/// The cells a level of a list stands in.
pub const DEPTH: usize = 2;

/// `text` as Markdown rows `cols` wide from cell `inset`, each after `lead`.
pub fn rows<'a, T: Aim>(
    (said, cols): (&Said, usize),
    text: &str,
    (role, inset): (Role, usize),
    lead: &Row<'a, T>,
) -> Vec<Row<'a, T>> {
    let rows = said.of(text, cols.saturating_sub(inset).max(1));
    let rows = rows.iter().map(|one| row(lead.clone(), one, (role, inset)));
    rows.collect()
}

/// `one` after `out`'s spans, from cell `inset`, its words in `role`.
pub fn row<'a, T: Aim>(
    mut out: Row<'a, T>,
    one: &Prose,
    (role, inset): (Role, usize),
) -> Row<'a, T> {
    let indent = inset + one.depth * DEPTH;
    if let Some(bullet) = one.mark {
        let said = bulleted(bullet);
        out.to(indent.saturating_sub(said.width() + 1));
        out.push(said);
    }
    out.to(indent);
    let quiet = if one.quoted { Role::Faint } else { role };
    for span in &one.spans {
        out.push(spanned(span, quiet));
    }
    out.ground = match (one.code, one.quoted) {
        (true, _) => Ground::Code,
        (false, true) => Ground::Quote,
        _ => Ground::Plain,
    };
    out.inset = inset;
    out
}

fn spanned<'a, T: Aim>(span: &crate::markdown::parse::Span, role: Role) -> Span<'a, T> {
    let text = span.text.clone();
    if span.rule {
        return Span::thin(text, Role::Faint);
    }
    if let Some(url) = &span.link {
        return Span::thin(text, Role::Accent).on(T::link(url.clone()));
    }
    let face = match (span.code, span.strong, span.em) {
        (true, ..) => Face::Code,
        (_, true, _) => Face::Strong,
        (_, _, true) => Face::Em,
        _ => Face::Thin,
    };
    Span::thin(text, role).face(face)
}

fn bulleted<'a, T: Clone>(bullet: Bullet) -> Span<'a, T> {
    match bullet {
        Bullet::Dot => Span::sign("•", Role::Faint),
        Bullet::Number(n) => Span::sign(format!("{n}."), Role::Faint),
        Bullet::Box(false) => Span::icon(Mark::Unticked, Role::Faint),
        Bullet::Box(true) => Span::icon(Mark::Ticked, Role::Ok),
    }
}

//! A row of Markdown as spans on the grid: its bullet, its words, its links a click each.

use groove_ui_kit::base::mark::Mark;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::markdown::Row as Prose;
use groove_ui_kit::markdown::parse::Bullet;

use super::Said;
use super::row::{Face, Ground, Row, Span};
use crate::hit::Target;

/// The cells a level of a list stands in.
const DEPTH: usize = 2;

/// `text` as Markdown rows `cols` wide from cell `inset`, each after `lead`.
pub(crate) fn rows<'a>(
    (said, cols): (&Said, usize),
    text: &str,
    (role, inset): (Role, usize),
    lead: &Row<'a>,
) -> Vec<Row<'a>> {
    let rows = said.of(text, cols.saturating_sub(inset).max(1));
    let rows = rows.iter().map(|one| row(lead.clone(), one, (role, inset)));
    rows.collect()
}

/// `one` after `out`'s spans, from cell `inset`, its words in `role`.
pub(crate) fn row<'a>(mut out: Row<'a>, one: &Prose, (role, inset): (Role, usize)) -> Row<'a> {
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

fn spanned<'a>(span: &groove_ui_kit::markdown::parse::Span, role: Role) -> Span<'a> {
    let text = span.text.clone();
    if span.rule {
        return Span::thin(text, Role::Faint);
    }
    if let Some(url) = &span.link {
        return Span::thin(text, Role::Accent).on(Target::Link(url.clone()));
    }
    let face = match (span.code, span.strong, span.em) {
        (true, ..) => Face::Code,
        (_, true, _) => Face::Strong,
        (_, _, true) => Face::Em,
        _ => Face::Thin,
    };
    Span::thin(text, role).face(face)
}

fn bulleted<'a>(bullet: Bullet) -> Span<'a> {
    match bullet {
        Bullet::Dot => Span::sign("•", Role::Faint),
        Bullet::Number(n) => Span::sign(format!("{n}."), Role::Faint),
        Bullet::Box(false) => Span::icon(Mark::Unticked, Role::Faint),
        Bullet::Box(true) => Span::icon(Mark::Ticked, Role::Ok),
    }
}

//! The Overview's head: the session's mark and its title, then `↗` to its task's page.

use groove_ui_kit::base::style::Role;

use super::Out;
use crate::hit::Target;
use crate::views::grid::rule::cut_end;
use crate::views::grid::{Row, Span};

pub(super) fn rows(out: &mut Out, page: Option<&str>) {
    let seen = out.seen;
    let mark = crate::about::about(seen.app, seen.open).mark();
    let room = seen
        .cols
        .saturating_sub(2 + if page.is_some() { 2 } else { 0 });
    let title = cut_end(&seen.open.session.title, room);
    let mut row = Row::of(vec![
        Span::icon(mark, Role::Faint),
        Span::gap(1),
        Span::named(title, Role::Text),
    ]);
    if let Some(url) = page {
        let target = Target::TaskPage(url.to_string());
        row.push(Span::gap(1));
        row.push(Span::thin("↗", Role::Faint).on(target.clone()));
        row.enter = Some(target.clone());
        row.acts.push(('o', target));
    }
    out.push(row);
    out.push(Row::blank());
}

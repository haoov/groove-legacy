//! The described view: a block each section, under a rule that folds it.

use std::rc::Rc;

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::{Described, Timestamp};
use groove_ui_kit::base::style::Role;

use super::super::ObjectView;
use super::super::opened::{Opened, Section};
use super::read::{events, usage};
use super::{argo, containers, destined, relations, revisions, sections};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::{self, Blocks, Fold, Grid, Ground, Row, Span, drawn, key_of};

/// A section: what its rule says after the fold, the ground it stands on, its rows.
pub(super) struct Part<'a> {
    pub section: Section,
    pub said: Vec<Span<'a>>,
    pub ground: Ground,
    /// Whether its rows stand on its ground, as its rule does.
    pub whole: bool,
    pub rows: Vec<Row<'a>>,
}

impl<'a> Part<'a> {
    pub(super) fn new(section: Section, rows: Vec<Row<'a>>) -> Self {
        let title = match section {
            Section::Policy => "SYNC POLICY".to_string(),
            other => format!("{other:?}").to_uppercase(),
        };
        Self {
            section,
            said: vec![Span::named(title, Role::Text)],
            ground: Ground::Plain,
            whole: false,
            rows,
        }
    }

    pub(super) fn count(mut self, count: usize) -> Self {
        self.said
            .push(Span::thin(format!(" · {count}"), Role::Faint));
        self
    }

    pub(super) fn note(mut self, note: String, role: Role) -> Self {
        self.said.extend([Span::gap(2), Span::thin(note, role)]);
        self
    }
}

/// The sections' rows, a block each, under the section's key.
pub(crate) struct Sheet<'a> {
    parts: Vec<(u64, Vec<Row<'a>>)>,
}

impl<'a> Blocks for Sheet<'a> {
    type Line = Row<'a>;

    fn count(&self) -> usize {
        self.parts.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'a>> {
        self.parts[at].1.clone()
    }

    fn size(&self, at: usize) -> usize {
        self.parts[at].1.len()
    }

    fn key(&self, at: usize) -> u64 {
        self.parts[at].0
    }
}

/// Whether `view` shows the object described: Describe, or Resources on anything but an Application.
pub(crate) fn describes(view: ObjectView, object: &Described) -> bool {
    match view {
        ObjectView::Describe => true,
        ObjectView::Resources => object.app.is_none(),
        _ => false,
    }
}

/// The open object described at `cols` characters, while its tab shows it so.
pub(crate) fn grid_of<'a>(
    app: &'a AppState,
    ui: &'a Ui,
    (cols, now): (usize, Timestamp),
) -> Option<Grid<Sheet<'a>>> {
    let tab = ui.session.resources.tab()?;
    let object = tab.link.read(app)?;
    if !describes(ui.session.object_view().unwrap_or(tab.view), object) {
        return None;
    }
    let parts = parts(app, (tab, object), (cols, now));
    let parts = parts.into_iter().map(|part| laid(part, tab, cols));
    let sheet = Sheet {
        parts: parts.collect(),
    };
    let starts = Rc::new(grid::count(&sheet));
    Some(Grid::new(sheet, starts))
}

pub(super) fn draw(ctx: &mut Ctx, body: Rect, app: &AppState, ui: &Ui) {
    drawn::<super::ObjectPane>(ctx, app, ui, body);
}

/// The section's rule, then its rows unless it is folded, then a blank; each row folds back to
/// the first row of its fold.
fn laid<'a>(part: Part<'a>, tab: &Opened, cols: usize) -> (u64, Vec<Row<'a>>) {
    let key = key_of(part.section);
    let open = !tab.shut.contains(&part.section);
    let target = Target::ResourceSection(part.section);
    let mut rule = Row::of(vec![Span::folded(open, Role::Faint), Span::gap(1)]);
    rule.spans.extend(part.said);
    let dashes = cols.saturating_sub(rule.width() + 2);
    rule.push(Span::gap(1));
    rule.push(Span::sign("─".repeat(dashes), Role::Ghost));
    let folds = Fold {
        target: target.clone(),
        head: (key, 0),
    };
    (rule.target, rule.fold, rule.ground) = (Some(target), Some(folds.clone()), part.ground);
    let mut rows = vec![rule];
    for mut row in part.rows.into_iter().filter(|_| open) {
        if part.whole {
            row.ground = part.ground;
        }
        let own = row.fold.take().map(|fold| {
            let first = rows.iter().position(|one| one.fold.as_ref() == Some(&fold));
            let at = first.unwrap_or(rows.len());
            Fold {
                head: (key, at),
                ..fold
            }
        });
        row.fold = own.or_else(|| Some(folds.clone()));
        rows.push(row);
    }
    rows.push(Row::blank());
    (key, rows)
}

/// Each section the object has, in order.
fn parts(
    app: &AppState,
    (tab, object): (&Opened, &Described),
    (cols, now): (usize, Timestamp),
) -> Vec<Part<'static>> {
    let pod = object.pod.as_deref();
    let argo = object.app.as_deref();
    let mut parts = argo.map(|one| argo::parts(one, now)).unwrap_or_default();
    if let Some(pod) = pod {
        let rows = sections::conditions(&pod.conditions, now);
        parts.push(Part::new(Section::Conditions, rows).count(pod.conditions.len()));
    }
    parts.extend(argo.map(|one| revisions::part(app, tab, (one, now))));
    let windows = app.cluster.store.windows.get(&tab.link.pod());
    parts.extend(argo.map(|one| argo::policy(one, windows.map(|(read, _)| read))));
    let facts = match argo {
        Some(one) => {
            let context = destined::context(app, &tab.link.context, &one.destination);
            argo::facts(one, context, app.cluster.found.is_some())
        }
        None => sections::summary(app, tab, object, now),
    };
    parts.push(Part::new(Section::Summary, sections::facts(facts)));
    if let Some(pod) = pod {
        let rows = containers::rows(tab, pod, usage(app, tab).as_ref(), now);
        parts.push(Part::new(Section::Containers, rows).count(pod.containers.len()));
    }
    for (section, pairs) in [
        (Section::Labels, &object.labels),
        (Section::Annotations, &object.annotations),
    ] {
        parts.push(Part::new(section, sections::pairs(pairs, cols)).count(pairs.len()));
    }
    if argo.is_none() {
        let related = relations::related(app, tab, object);
        let part = Part::new(Section::Relations, related.rows).count(related.total);
        parts.push(match related.owner {
            Some(owner) => part.note(owner, Role::Faint),
            None => part,
        });
    }
    parts.push(happened(app, (tab, object), now));
    parts
}

/// The events about the object, warnings first, and how many warn.
fn happened(app: &AppState, (tab, object): (&Opened, &Described), now: Timestamp) -> Part<'static> {
    let events = events(app, tab, object);
    let rows: Vec<_> = events.iter().filter_map(|one| one.event.as_ref()).collect();
    let warned = rows.iter().filter(|one| one.warning).count();
    let part = Part::new(Section::Events, sections::events(&rows, now)).count(rows.len());
    match warned {
        0 => part,
        _ => part.note(format!("{warned} warning"), Role::Warn),
    }
}

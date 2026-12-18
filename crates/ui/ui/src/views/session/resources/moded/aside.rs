//! The Kubernetes sidebar on the grid: the lists pinned, the objects open, the kinds.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::{KubeKind, Pin};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::widgets::Heading;

use super::super::opened::{Link, Opened};
use super::super::sidebar::{self, Line};
use super::super::{list, pins, scope};
use crate::Ui;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::grid::{Fold, Folding, Itemed, Look, Out, Row, Span, key_of};
use crate::views::session::aside::rows::{INDENT, cap, closing};

/// The blocks: the lists pinned, the objects open, the kinds.
const LISTS: u64 = 0x4c49_5354;
const OPEN: u64 = 0x4f50_454e;
const KINDS: u64 = 0x4b49_4e44;

/// `KUBERNETES · 2 contexts`.
pub fn head(ctx: &mut Ctx, app: &AppState, row: Rect) {
    let count = app
        .session
        .selected()
        .map_or(0, |one| scope::contexts(one).len());
    let said = match count {
        1 => "1 context".to_string(),
        many => format!("{many} contexts"),
    };
    Heading::new("kubernetes")
        .note(&said)
        .fold(true)
        .draw(ctx, row);
}

/// The stamps of what the rows read.
pub(crate) fn stamp(app: &AppState, ui: &Ui) -> u64 {
    let held = &ui.session.resources;
    let read = (app.session.selected_stamp(), app.cluster.store.discovered);
    let own = (held.hidden_contexts.stamp(), held.opened.stamp());
    key_of((read, own, held.folded.stamp()))
}

/// The list, the object and the kind the middle shows.
pub(crate) fn chosen(app: &AppState, ui: &Ui) -> Vec<Target> {
    let held = &ui.session.resources;
    let Some(open) = app.session.selected() else {
        return Vec::new();
    };
    let kind = scope::kind(app, open, held).map(Target::ResourceKind);
    let pin = pins::shown(app, open, held).map(|one| Target::PinnedList(Box::new(one)));
    let tab = held.showing.map(Target::ResourceTab);
    [kind, pin, tab].into_iter().flatten().collect()
}

/// What an open object stands for.
fn linked(link: &Link) -> u64 {
    key_of((
        &link.context,
        &link.kind.group,
        &link.kind.kind,
        &link.namespace,
        &link.name,
    ))
}

/// What a kind stands for.
fn kinded(kind: &KubeKind) -> u64 {
    key_of((&kind.group, &kind.kind))
}

pub(crate) fn blocks<'a>(app: &'a AppState, ui: &'a Ui, cols: usize) -> Vec<(u64, Itemed<'a>)> {
    let mut out = Vec::new();
    let pinned = app.session.selected().map(|one| one.pins.as_slice());
    let pinned = pinned.unwrap_or_default();
    if !pinned.is_empty() {
        let mut items = Out::new(&());
        items.item("lists");
        items.push(cap("lists", pinned.len()));
        for pin in pinned {
            items.item((kinded(&pin.kind), pins::scope_of(pin)));
            items.push(pinned_row(pin));
        }
        out.push((LISTS, items.itemed()));
    }
    let opened = &ui.session.resources.opened;
    if !opened.is_empty() {
        let mut items = Out::new(&());
        items.item("open");
        items.push(cap("open", opened.len()));
        for (at, one) in opened.iter().enumerate() {
            items.item(linked(&one.link));
            items.push(open_row((at, one)));
        }
        out.push((OPEN, items.itemed()));
    }
    out.push((KINDS, kinds(app, ui, cols)));
    out
}

/// `KINDS`, then each heading folding over its kinds.
fn kinds<'a>(app: &AppState, ui: &Ui, cols: usize) -> Itemed<'a> {
    let mut out = Out::new(&());
    out.item("kinds");
    out.push(cap("kinds", 0));
    let mut back = None;
    for one in sidebar::shown(app, ui) {
        match one {
            Line::Heading(group, open) => {
                out.item(group.label());
                let target = Target::ResourceGroup(group.clone());
                let said = vec![Span::sign(group.label().to_uppercase(), Role::Faint)];
                let fold = Fold::new(Look::Node(0, Role::Faint), said, (target, open));
                back = Some(fold.back());
                out.push(fold.head(cols));
            }
            Line::Kind(kind) => {
                out.item(kinded(&kind));
                out.push(kind_row(&kind, back.clone()));
            }
        }
    }
    out.itemed()
}

/// A kind under its heading, folding back to it.
fn kind_row<'a>(kind: &KubeKind, back: Option<Folding>) -> Row<'a> {
    let mut row = Row::blank();
    row.to(INDENT)
        .push(Span::named(list::plural(kind), Role::Muted));
    row.target = Some(Target::ResourceKind(kind.clone()));
    row.fold = back;
    row
}

/// `Pods  staging / shop`, its cross under the pointer.
fn pinned_row<'a>(pin: &Pin) -> Row<'a> {
    let mut row = Row::of(vec![
        Span::named(list::plural(&pin.kind), Role::Text),
        Span::gap(1),
        Span::thin(pins::scope_of(pin), Role::Ghost),
    ]);
    closing(&mut row, Target::Unpin(Box::new(pin.clone())));
    row.target = Some(Target::PinnedList(Box::new(pin.clone())));
    row
}

/// `POD  api-0`, its cross under the pointer.
fn open_row<'a>((at, one): (usize, &Opened)) -> Row<'a> {
    let mut row = Row::of(vec![
        Span::sign(one.link.kind.kind.to_uppercase(), Role::Ghost),
        Span::gap(1),
        Span::named(one.link.name.clone(), Role::Text),
    ]);
    closing(&mut row, Target::ResourceClose(at));
    row.target = Some(Target::ResourceTab(at));
    row
}

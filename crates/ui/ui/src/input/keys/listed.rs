//! The sidebar's list from the keyboard: the arrows walk its rows, Enter does what a click
//! does, Left and Right fold, `[` and `]` change the list.

use groove_controllers::{AppState, Command};

use super::super::Key;
use crate::hit::{Hits, Target};
use crate::layout::Layout;
use crate::views::session::files::{Stop, stops};
use crate::{Focus, Ui};
use groove_ui_kit::base::ctx::Metrics;

pub(super) fn in_list(
    key: Key,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Vec<Command> {
    let rows = stops(app, ui, &seen.1.tokens());
    let at = rows
        .iter()
        .position(|one| ui.hover.as_ref() == Some(&one.target));
    match key {
        Key::Up | Key::Down | Key::Home | Key::End | Key::PageUp | Key::PageDown => {
            stepped(key, ui, app, (&rows, at), seen)
        }
        Key::Enter => match at {
            Some(at) => entered(rows[at].target.clone(), ui, app, seen),
            None => {
                ui.focus = Focus::Middle;
                Vec::new()
            }
        },
        Key::Char(' ') => match at {
            Some(at) => shown(rows[at].target.clone(), ui, app, seen),
            None => Vec::new(),
        },
        Key::Left | Key::Right => {
            if let Some(at) = at {
                folded(&rows[at].target, ui, key == Key::Right);
            }
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// The row above or below the one stood on, scrolled into view.
fn stepped(
    key: Key,
    ui: &mut Ui,
    app: &AppState,
    (rows, at): (&[Stop], Option<usize>),
    (hits, metrics): (&Hits, Metrics),
) -> Vec<Command> {
    let from = at.or_else(|| first_shown(rows, app, hits));
    let next = match (from, at) {
        (Some(from), None) if matches!(key, Key::Up | Key::Down) => Some(from),
        (from, _) => {
            let tall = Layout::of(metrics, ui).sidebar.h;
            let half = super::panes::halved(tall, metrics.tokens().row);
            super::panes::stepped(key, from, (rows.len(), half))
        }
    };
    let Some(stop) = next.and_then(|next| rows.get(next)) else {
        return Vec::new();
    };
    ui.hover = Some(stop.target.clone());
    followed(stop, (ui, app), hits, metrics);
    Vec::new()
}

/// Where the arrows start when no row is stood on: the open file, else the first row drawn.
fn first_shown(rows: &[Stop], app: &AppState, hits: &Hits) -> Option<usize> {
    let open = app
        .workspace
        .active()
        .map(|one| Target::File(one.path.clone()));
    let open = rows
        .iter()
        .position(|one| Some(&one.target) == open.as_ref());
    let drawn = || {
        rows.iter()
            .position(|one| hits.rect_of(&one.target).is_some())
    };
    open.or_else(drawn).or((!rows.is_empty()).then_some(0))
}

/// The list scrolled until the row stands whole inside it.
fn followed(stop: &Stop, (ui, app): (&mut Ui, &AppState), hits: &Hits, metrics: Metrics) {
    let bottom = Layout::of(metrics, ui).sidebar.bottom();
    let which = crate::views::session::files::moded::listed_by(app, ui);
    let offset = ui.offset(which);
    let to = match hits.rect_of(&stop.target) {
        Some(rect) if rect.bottom() > bottom => offset + rect.bottom() - bottom,
        Some(_) => offset,
        None if stop.top < offset => stop.top,
        None => offset + stop.height,
    };
    ui.set_offset(which, to);
}

/// Enter: what a click on the row does; a file hands the keys to the code.
fn entered(target: Target, ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let file = matches!(target, Target::File(_) | Target::OpenTab(_));
    let commands = crate::input::pointer::act_on(target, ui, app, seen);
    if file {
        ui.focus = Focus::Middle;
    }
    commands
}

/// Space: what a click on the row does, the keys kept in the sidebar.
fn shown(target: Target, ui: &mut Ui, app: &AppState, seen: (&Hits, Metrics)) -> Vec<Command> {
    let focus = ui.focus;
    let commands = crate::input::pointer::act_on(target, ui, app, seen);
    ui.focus = focus;
    commands
}

/// Left shuts a folder, Right opens it, in the tree and in the changed list alike.
fn folded(target: &Target, ui: &mut Ui, open: bool) {
    if let Target::ResourceGroup(group) = target {
        let folded = &mut ui.session.resources.folded;
        if folded.contains(group) == open {
            groove_types::toggle(folded, group.clone());
        }
        return;
    }
    let (held, path, holds_open) = match target {
        Target::Dir(path) => (&mut ui.session.opened, path, true),
        Target::Group(dir) => (&mut ui.session.closed, dir, false),
        _ => return,
    };
    let wanted = open == holds_open;
    let has = held.contains(path);
    if wanted != has {
        groove_types::toggle(held, path.clone());
    }
}

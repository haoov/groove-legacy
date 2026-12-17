//! NORMAL on a pane of the grid: the held row walked, folded, entered, acted on or copied.

use groove_controllers::{AppState, Command, workspace};
use groove_ui_kit::base::ctx::Metrics;

use crate::Ui;
use crate::hit::{Hits, Target};
use crate::keymap::Normal;
use crate::views::grid::{Pane, RowKey, Sight, kept, scrolled, walked};

/// What the key does on the held row, read before the grid lets go of the state.
enum Then {
    Press(Target, Option<RowKey>),
    Copy(String),
    Walk(Option<RowKey>, f32),
}

/// What a NORMAL key does on pane `P`; `None` when it is none of the pane's keys.
pub(crate) fn keyed<P: Pane>(
    act: Normal,
    ui: &mut Ui,
    app: &AppState,
    seen: (&Hits, Metrics),
) -> Option<Vec<Command>> {
    Some(match then::<P>(act, ui, app, seen)? {
        Then::Copy(text) => vec![Command::Workspace(workspace::Command::CopyText { text })],
        Then::Press(target, head) => {
            let sent = super::super::pointer::pressed(target, ui, app, seen);
            if head.is_some() {
                P::place_mut(ui).held = head;
            }
            sent
        }
        Then::Walk(held, scroll) => {
            let place = P::place_mut(ui);
            (place.held, place.scroll) = (held, scroll);
            Vec::new()
        }
    })
}

fn then<P: Pane>(act: Normal, ui: &Ui, app: &AppState, seen: (&Hits, Metrics)) -> Option<Then> {
    let laid = P::laid(seen.0);
    let grid = P::grid(app, ui, (laid.cols, seen.1.now))?;
    let sight = Sight {
        rows: grid.len(),
        line: seen.1.tokens().line,
        room: laid.room.h,
        foot: P::ENDED,
        pinned: grid.pinned,
    };
    let place = P::place(ui);
    let scroll = scrolled::<P>(sight, place.scroll);
    let now = place.held.and_then(|one| grid.find(one));
    let held = now.and_then(|at| grid.line(at)).map(|(row, _)| row);
    Some(match act {
        Normal::Copy => Then::Copy(held?.text()),
        Normal::Fold => {
            let fold = held?.fold?;
            Then::Press(fold.target, Some(fold.head))
        }
        Normal::Open => {
            let held = held?;
            match (held.entered().cloned(), held.fold) {
                (Some(target), _) => Then::Press(target, None),
                (None, Some(fold)) => Then::Press(fold.target, Some(fold.head)),
                (None, None) => return None,
            }
        }
        Normal::Left | Normal::Right => {
            let [left, right] = held?.sides?;
            let side = if act == Normal::Left { left } else { right };
            Then::Press(side, place.held)
        }
        Normal::Act(key) => {
            let own = held.and_then(|row| found(&row.acts, key));
            Then::Press(own.or_else(|| found(&P::acts(app, ui), key))?, None)
        }
        _ => {
            let (to, scroll) = walked(act, sight, || grid.heads(), (now, scroll))?;
            Then::Walk(grid.key_at(to), kept::<P>(sight, scroll))
        }
    })
}

fn found(acts: &[(char, Target)], key: char) -> Option<Target> {
    acts.iter()
        .find(|(one, _)| *one == key)
        .map(|(_, target)| target.clone())
}

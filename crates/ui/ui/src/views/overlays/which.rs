//! Which-key: after a prefix, the keys that may follow it, those the region does not hear dimmed.

use groove_controllers::AppState;
use groove_ui_kit::base::style::Role;
use groove_ui_kit::base::tokens::WHICH_MS;
use groove_ui_kit::shape::{band, kept_in};
use groove_ui_kit::widgets::menu_pane;

use crate::ctx::Ctx;
use crate::grid::{Row, Span, paint};
use crate::input::Key;
use crate::keymap::{Bare, GROUPS, every};
use crate::{Region, Ui};

/// The keys typed, then a row for each key after them: a group's, then the one `region` hears.
pub(crate) fn rows(typed: &str, region: Region) -> Vec<Row<'static>> {
    let shown = typed.replace(' ', "space ");
    let mut rows = vec![Row::of(vec![
        Span::gap(1),
        Span::named(shown.trim_end().to_string(), Role::Accent),
    ])];
    let groups = GROUPS
        .iter()
        .filter(|(keys, _)| keys.len() == typed.len() + 1 && keys.starts_with(typed));
    for (keys, label) in groups {
        let key = keys.chars().last().unwrap_or(' ');
        rows.push(said(key, &format!("+{label}"), true));
    }
    for (key, one) in after(typed, region) {
        rows.push(said(key, one.label, one.regions.contains(&region)));
    }
    rows
}

/// Each key after `typed`, by the entry `region` hears where two share it.
fn after(typed: &str, region: Region) -> Vec<(char, &'static Bare)> {
    let mut keys: Vec<(char, &Bare)> = Vec::new();
    for one in every().filter(|one| one.prefix == typed) {
        let Key::Char(key) = one.key else { continue };
        let heard = one.regions.contains(&region);
        match keys.iter().position(|(seen, _)| *seen == key) {
            Some(at) if heard => keys[at].1 = one,
            Some(_) => {}
            None => keys.push((key, one)),
        }
    }
    keys
}

/// `key  what it does`, dimmed where the region does not hear it.
fn said(key: char, label: &str, heard: bool) -> Row<'static> {
    let (lead, words) = match heard {
        true => (Role::Accent, Role::Text),
        false => (Role::Ghost, Role::Ghost),
    };
    Row::of(vec![
        Span::gap(1),
        Span::named(key.to_string(), lead),
        Span::gap(2),
        Span::thin(label.to_string(), words),
    ])
}

/// The keys after the prefix waiting, at the window's lower right over its status lines.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui) {
    if ui.prefix.is_empty() || ctx.tick < ui.prefixed + WHICH_MS {
        return;
    }
    let rows = rows(&ui.prefix, ui.region(app));
    if rows.is_empty() {
        return;
    }
    let cell = ctx.cell;
    let wide = rows.iter().map(Row::width).max().unwrap_or_default() + 2;
    let size = (wide as f32 * cell.width, rows.len() as f32 * cell.height);
    let room = ctx.window;
    let gap = ctx.tokens.md;
    let at = (
        room.right() - size.0 - gap,
        room.bottom() - size.1 - gap - ctx.tokens.bar,
    );
    let card = kept_in(at, size, room);
    ctx.layer();
    menu_pane(ctx, card);
    for (at, row) in rows.iter().enumerate() {
        paint(ctx, band(card, at as f32 * cell.height, cell.height), row);
    }
}

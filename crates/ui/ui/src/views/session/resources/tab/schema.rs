//! An object's SCHEMA view: its kind's fields as a tree of rows, each field a block.

use groove_controllers::AppState;
use groove_types::SchemaField;
use groove_ui_kit::base::style::Role;

use super::super::opened::Opened;
use crate::hit::Target;
use crate::views::grid::{Fold, Row, Span, key_of};
use crate::views::session::agent_pane::grid::wrap;

/// Each field shown, a block each: its row, then what it says under its name.
pub(super) fn blocks(app: &AppState, tab: &Opened, cols: usize) -> Vec<(u64, Vec<Row<'static>>)> {
    let link = &tab.link;
    let Some(fields) = app.cluster.store.schema(&link.context, &link.kind) else {
        let reading = Span::thin("reading the kind's fields…", Role::Faint);
        return vec![(0, vec![Row::of(vec![Span::gap(2), reading])])];
    };
    let mut out = Vec::new();
    walk(fields, (None, 0), (tab, cols), &mut out);
    out
}

pub fn folded_key(path: &str) -> String {
    format!("schema:{path}")
}

fn open(tab: &Opened, path: &str) -> bool {
    tab.toggled.get(&folded_key(path)).copied().unwrap_or(false)
}

fn walk(
    fields: &[SchemaField],
    (above, depth): (Option<&str>, usize),
    (tab, cols): (&Opened, usize),
    out: &mut Vec<(u64, Vec<Row<'static>>)>,
) {
    for field in fields {
        let path = above.map_or(field.name.clone(), |above| {
            format!("{above}.{}", field.name)
        });
        let unfolded = open(tab, &path);
        let rows = rows(field, (&path, above, depth), unfolded, cols);
        out.push((key_of(&path), rows));
        if unfolded {
            walk(&field.fields, (Some(&path), depth + 1), (tab, cols), out);
        }
    }
}

/// `▸ containers  []Container  required`, then its description; a leaf folds its parent.
fn rows(
    field: &SchemaField,
    (path, above, depth): (&str, Option<&str>, usize),
    open: bool,
    cols: usize,
) -> Vec<Row<'static>> {
    let at = depth * 2;
    let folds = !field.fields.is_empty();
    let lead = match folds {
        true => vec![Span::gap(at), Span::folded(open, Role::Ghost), Span::gap(1)],
        false => vec![Span::gap(at + 2)],
    };
    let mut row = Row::of(lead);
    row.push(Span::named(field.name.clone(), Role::Text));
    row.push(Span::gap(2))
        .push(Span::thin(field.ty.clone(), Role::Accent));
    if field.required {
        row.push(Span::gap(2))
            .push(Span::thin("required", Role::Attention));
    }
    let fold = |path: &str| Fold {
        target: Target::SchemaField(path.to_string()),
        head: (key_of(path), 0),
    };
    let fold = match folds {
        true => Some(fold(path)),
        false => above.map(fold),
    };
    row.target = folds.then(|| Target::SchemaField(path.to_string()));
    row.fold.clone_from(&fold);
    let said = wrap(&field.description, cols.saturating_sub(at + 4));
    let mut out = vec![row];
    out.extend(said.into_iter().map(|piece| {
        let mut row = Row::of(vec![Span::gap(at + 2), Span::thin(piece, Role::Faint)]);
        row.fold.clone_from(&fold);
        row
    }));
    out
}

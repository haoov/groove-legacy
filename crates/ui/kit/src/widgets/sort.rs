//! A header's order: what a click on it does, and the rows in the order of one column.

use std::cmp::Ordering;

/// A click on `column`'s header: ascending first, then turned round, then the rows' own order.
pub fn sort_clicked<K: PartialEq>(sort: Option<(K, bool)>, column: K) -> Option<(K, bool)> {
    match sort {
        Some((at, false)) if at == column => Some((at, true)),
        Some((at, true)) if at == column => None,
        _ => Some((column, false)),
    }
}

/// The rows' places in the order of one column: by value where both have one, else by text.
pub fn ranked(texts: &[&str], values: &[Option<f64>], descending: bool) -> Vec<usize> {
    let mut places: Vec<usize> = (0..texts.len()).collect();
    places.sort_by(|a, b| {
        let order = match (values[*a], values[*b]) {
            (Some(x), Some(y)) => x.partial_cmp(&y).unwrap_or(Ordering::Equal),
            _ => texts[*a].cmp(texts[*b]),
        };
        if descending { order.reverse() } else { order }
    });
    places
}

//! What each list holds, narrowed by the find row and in the order it is drawn.

use groove_controllers::AppState;
use groove_controllers::session_service::Living;
use groove_types::{ReviewMr, SessionId, Task, Timestamp};

use super::List;
use super::keys::{Key, key};
use crate::Ui;

/// One row of a list.
#[derive(Debug, Clone, Copy)]
pub enum Item<'a> {
    Live(&'a Living),
    /// A task no session works, at its place in the user's order, counted from one.
    Next(&'a Task, usize),
    Review(&'a ReviewMr),
}

impl Item<'_> {
    pub fn title(&self) -> &str {
        match self {
            Item::Live(living) => &living.session.title,
            Item::Next(task, _) => &task.title,
            Item::Review(mr) => &mr.title,
        }
    }
}

/// The rows of the list shown, as the find row narrows them and its order sorts them.
pub fn items<'a>(app: &'a AppState, ui: &Ui) -> Vec<Item<'a>> {
    let board = &ui.board;
    let words: Vec<String> = board
        .query()
        .split_whitespace()
        .map(str::to_lowercase)
        .collect();
    let found = |item: &Item<'_>| {
        let title = item.title().to_lowercase();
        words.iter().all(|word| title.contains(word.as_str()))
    };
    let mut out: Vec<Item<'a>> = listed(app, board.list).into_iter().filter(found).collect();
    if let Some((column, descending)) = board.sort() {
        let now = Timestamp::now();
        let keys: Vec<Key> = out.iter().map(|one| key(app, one, column, now)).collect();
        let texts: Vec<&str> = keys.iter().map(|(text, _)| text.as_str()).collect();
        let values: Vec<Option<f64>> = keys.iter().map(|(_, value)| *value).collect();
        let places = groove_ui_kit::widgets::ranked(&texts, &values, descending);
        out = places.into_iter().map(|at| out[at]).collect();
    }
    out
}

/// How many rows a list holds, unnarrowed.
pub fn count(app: &AppState, list: List) -> usize {
    listed(app, list).len()
}

/// Every row of one list, as the data gives them.
fn listed(app: &AppState, list: List) -> Vec<Item<'_>> {
    match list {
        List::Live => {
            let mut living: Vec<&Living> = app.session.living.iter().collect();
            living.sort_by_key(|one| std::cmp::Reverse(one.opened));
            living.into_iter().map(Item::Live).collect()
        }
        List::Next => {
            let left = app.task.waiting(&app.session.worked());
            let planned = app.task.planned(&left);
            let place = planned.into_iter().enumerate();
            place
                .map(|(at, one)| Item::Next(one.task, at + 1))
                .collect()
        }
        List::Review => {
            let live = |mr: &ReviewMr| app.session.get(&SessionId::new(mr.session_id())).is_some();
            let asked = app.delivery.reviews.iter();
            let mut asked: Vec<&ReviewMr> = asked.filter(|mr| !mr.approved && !live(mr)).collect();
            asked.sort_by_key(|one| std::cmp::Reverse(one.updated_at));
            asked.into_iter().map(Item::Review).collect()
        }
    }
}

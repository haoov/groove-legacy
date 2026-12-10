//! The rail's order: two sections the user sorts by hand.

use std::cmp::Reverse;

use groove_types::{Section, SessionId};

use crate::{Open, State};

/// Where one session stands now: its section and its rank there, as the store keeps them.
pub type Place = (SessionId, Section, Option<i64>);

impl State {
    /// The sessions the rail lists in `section`, in the user's order.
    /// The unranked stand first, the last opened on top.
    pub fn in_section(&self, section: Section) -> Vec<&Open> {
        let mut tops: Vec<(usize, &Open)> = self
            .open
            .iter()
            .enumerate()
            .filter(|(_, one)| one.state.section == section)
            .collect();
        tops.sort_by_key(|(at, one)| {
            let rank = one.state.rank;
            (
                rank.is_some(),
                rank,
                Reverse(one.state.opened_at),
                Reverse(*at),
            )
        });
        tops.into_iter().map(|(_, one)| one).collect()
    }

    /// `id` put at `index` of `section`, the section ranked again from zero.
    /// Returns every place that changed.
    pub fn place(&mut self, id: &SessionId, section: Section, index: usize) -> Vec<Place> {
        if self.get(id).is_none() {
            return Vec::new();
        }
        let mut order: Vec<SessionId> = self
            .in_section(section)
            .into_iter()
            .map(|one| one.session.id.clone())
            .filter(|one| one != id)
            .collect();
        order.insert(index.min(order.len()), id.clone());
        let mut places = Vec::new();
        for (rank, one) in order.into_iter().enumerate() {
            let rank = Some(rank as i64);
            let Some(open) = self.get_mut(&one) else {
                continue;
            };
            if open.state.section != section || open.state.rank != rank {
                open.state.section = section;
                open.state.rank = rank;
                places.push((one, section, rank));
            }
        }
        places
    }
}

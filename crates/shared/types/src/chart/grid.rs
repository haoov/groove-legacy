//! Where each card of a graphs panel stands: cells on a grid of 12 columns, rising to fill gaps.

/// The columns across the panel.
pub const COLUMNS: u8 = 12;

/// A card's cells: its first column and row, its width in columns and height in rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct Place {
    pub x: u8,
    pub y: u16,
    pub w: u8,
    pub h: u8,
}

impl Place {
    /// The smallest card: a quarter of the panel, tall enough for its plot.
    pub const LEAST: (u8, u8) = (3, 8);
    /// A new card: half the panel.
    pub const SIZE: (u8, u8) = (6, 14);

    /// A new card's size at the grid's first cell.
    pub fn default_at() -> Place {
        Place {
            x: 0,
            y: 0,
            w: Self::SIZE.0,
            h: Self::SIZE.1,
        }
    }

    fn right(self) -> u8 {
        self.x + self.w
    }

    pub fn bottom(self) -> u16 {
        self.y + u16::from(self.h)
    }

    fn overlaps(self, other: Place) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }

    /// Inside the grid and no smaller than the least card.
    pub fn kept(self) -> Place {
        let w = self.w.clamp(Self::LEAST.0, COLUMNS);
        Place {
            x: self.x.min(COLUMNS - w),
            y: self.y,
            w,
            h: self.h.max(Self::LEAST.1),
        }
    }
}

/// Every card risen as far as the cards above let it, taken top to bottom, left to right.
pub fn settled(cards: &[(i64, Place)]) -> Vec<(i64, Place)> {
    let mut order: Vec<(i64, Place)> = cards.iter().map(|(id, at)| (*id, at.kept())).collect();
    order.sort_by_key(|(id, at)| (at.y, at.x, *id));
    let mut out: Vec<(i64, Place)> = Vec::with_capacity(order.len());
    for (id, mut at) in order {
        let hits = |at: Place| out.iter().any(|(_, other)| other.overlaps(at));
        while hits(at) {
            at.y += 1;
        }
        while at.y > 0 && !hits(Place { y: at.y - 1, ..at }) {
            at.y -= 1;
        }
        out.push((id, at));
    }
    out
}

/// `id` put at `to`: a card it lands on goes above it where there is room, else below it;
/// then every card settled.
pub fn moved(cards: &[(i64, Place)], id: i64, to: Place) -> Vec<(i64, Place)> {
    let to = to.kept();
    let mut placed: Vec<(i64, Place)> = vec![(id, to)];
    let mut rest: Vec<(i64, Place)> = cards
        .iter()
        .filter(|(one, _)| *one != id)
        .copied()
        .collect();
    rest.sort_by_key(|(one, at)| (at.y, at.x, *one));
    for (one, mut at) in rest {
        let hits = |at: Place| placed.iter().any(|(_, other)| other.overlaps(at));
        if to.overlaps(at) {
            let above = to.y.checked_sub(u16::from(at.h)).map(|y| Place { y, ..at });
            if let Some(above) = above.filter(|one| !hits(*one)) {
                placed.push((one, above));
                continue;
            }
        }
        while let Some(below) = placed
            .iter()
            .filter(|(_, other)| other.overlaps(at))
            .map(|(_, other)| other.bottom())
            .max()
        {
            at.y = below;
        }
        placed.push((one, at));
    }
    settled(&placed)
}

/// The first cells a new card of `size` fits in, top to bottom, left to right.
pub fn free(cards: &[(i64, Place)], size: (u8, u8)) -> Place {
    let held: Vec<Place> = settled(cards).into_iter().map(|(_, at)| at).collect();
    let shape = Place {
        x: 0,
        y: 0,
        w: size.0,
        h: size.1,
    }
    .kept();
    let fits = |at: Place| !held.iter().any(|other| other.overlaps(at));
    let bottom = held.iter().map(|one| one.bottom()).max().unwrap_or(0);
    for y in 0..=bottom {
        for x in 0..=COLUMNS - shape.w {
            let at = Place { x, y, ..shape };
            if fits(at) {
                return at;
            }
        }
    }
    Place { y: bottom, ..shape }
}

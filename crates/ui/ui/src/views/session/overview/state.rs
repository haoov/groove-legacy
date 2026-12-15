use crate::views::grid::{Counted, Said};

/// The row held on the Overview, its prose laid out, where its blocks start.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct OverviewUi {
    pub held: Option<super::grid::Held>,
    pub said: Said,
    pub counted: Counted<super::grid::Key>,
}

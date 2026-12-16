use crate::views::grid::{Counted, Place, Said};

/// Where the Overview stands, its prose laid out, where its blocks start.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct OverviewUi {
    pub place: Place,
    pub said: Said,
    pub counted: Counted<super::grid::Key>,
}

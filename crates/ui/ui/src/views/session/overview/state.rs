use crate::views::grid::{Counted, Place, Said};

/// Where the Overview stands, and its prose laid out.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct OverviewUi {
    pub place: Place,
    pub said: Said,
    pub counted: Counted,
}

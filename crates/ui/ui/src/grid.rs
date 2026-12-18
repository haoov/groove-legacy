//! The kit's grid bound to the app: its rows aim at a `Target`, its panes stand in `Ui`.

mod out;
mod pane;
mod walk;

use groove_ui_kit::grid as kit;

use crate::hit::Target;

#[cfg(test)]
pub(crate) use kit::sound;
pub(crate) use kit::{
    AGED, Aim, Blocks, Cached, Face, Grid, Ground, Ink, Item, PAST, Pen, RowKey, Said, Sight,
    Since, Table, here, key_of, lined, paint, prose, sheet, table, whole, width,
};
pub(crate) use out::Out;
pub(crate) use pane::{Drew, Pane, Place, drawn, kept, scrolled};
pub(crate) use walk::walked;

pub(crate) type Row<'a> = kit::Row<'a, Target>;
pub(crate) type Span<'a> = kit::Span<'a, Target>;
pub(crate) type Folding = kit::Folding<Target>;
pub(crate) type Fold<'a> = kit::Fold<'a, Target>;
pub(crate) type Look<'a> = kit::Look<'a, Target>;
pub(crate) type Field<'a> = kit::Field<'a, Target>;
pub(crate) type Choice = kit::Choice<Target>;
pub(crate) type Typed = kit::Typed<Target>;
pub(crate) type Itemed<'a> = kit::Itemed<'a, Target>;
pub(crate) type Counted = kit::Counted<Target>;
pub(crate) type Sheet = kit::Sheet<Target>;

pub(crate) mod counted {
    pub(crate) type Laid = groove_ui_kit::grid::counted::Laid<crate::hit::Target>;
}

pub(crate) mod overlay {
    pub(crate) use groove_ui_kit::grid::overlay::*;
    pub(crate) type Marks = groove_ui_kit::grid::overlay::Marks<crate::hit::Target>;
}

pub(crate) mod rule {
    pub(crate) use groove_ui_kit::grid::rule::*;
    pub(crate) type Piece = groove_ui_kit::grid::rule::Piece<crate::hit::Target>;
}

impl Aim for Target {
    fn card(key: String) -> Self {
        Target::CardFold(key)
    }

    fn link(url: String) -> Self {
        Target::Link(url)
    }

    fn sort(label: String) -> Self {
        Target::ResourceSort(label)
    }

    fn edge(label: String) -> Self {
        Target::ResourceEdge(label)
    }
}

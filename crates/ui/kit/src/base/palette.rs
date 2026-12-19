//! The flavour the config names, and the colour of each hue a context can take.

use groove_gfx::{Color, Palette};
use groove_types::{Hue, ThemeName};

pub(crate) fn flavour(theme: ThemeName) -> Palette {
    match theme {
        ThemeName::Defense => Palette::DEFENSE,
        ThemeName::DefenseLight => Palette::DEFENSE_LIGHT,
        ThemeName::Retro => Palette::RETRO,
    }
}

pub(crate) fn hue(palette: &Palette, hue: Hue) -> Color {
    match hue {
        Hue::Sapphire => palette.sapphire,
        Hue::Mauve => palette.mauve,
        Hue::Pink => palette.pink,
        Hue::Teal => palette.teal,
        Hue::Flamingo => palette.flamingo,
        Hue::Sky => palette.sky,
    }
}

/// A terminal colour, resolved.
#[derive(
    Clone, Copy, PartialEq, Eq, Hash, Debug, Default, serde::Serialize, serde::Deserialize,
)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn hex(rgb: u32) -> Self {
        Self {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
        }
    }

    /// Two thirds of the light: the `dim` attribute.
    pub const fn dimmed(self) -> Self {
        Self {
            r: (self.r as u16 * 2 / 3) as u8,
            g: (self.g as u16 * 2 / 3) as u8,
            b: (self.b as u16 * 2 / 3) as u8,
        }
    }
}

/// One cell of a terminal screen. `bg` is `None` on the default background.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ScreenCell {
    pub ch: char,
    pub fg: Rgb,
    pub bg: Option<Rgb>,
    pub bold: bool,
    /// The second half of a wide character.
    pub spacer: bool,
}

/// The visible grid of a terminal, cursor in `(col, row)`.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Screen {
    pub cols: usize,
    pub rows: usize,
    pub cells: Vec<ScreenCell>,
    pub cursor: Option<(usize, usize)>,
    /// What the pointer has selected, as the columns of each row it covers.
    pub selected: Vec<Selected>,
}

/// One row's selected columns, `from` up to but not including `to`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Selected {
    pub row: usize,
    pub from: usize,
    pub to: usize,
}

impl Screen {
    pub fn cell(&self, col: usize, row: usize) -> &ScreenCell {
        &self.cells[row * self.cols + col]
    }

    /// One row's characters, trailing blanks trimmed.
    pub fn line(&self, row: usize) -> String {
        let text: String = (0..self.cols)
            .map(|c| self.cell(c, row))
            .filter(|c| !c.spacer)
            .map(|c| c.ch)
            .collect();
        text.trim_end().to_string()
    }
}

/// The sixteen ANSI colours and the three defaults.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct AnsiPalette {
    pub colors: [Rgb; 16],
    pub foreground: Rgb,
    pub background: Rgb,
    pub cursor: Rgb,
}

impl AnsiPalette {
    /// Cyber defense: the theme's coral, teal-green, amber and cyans, on its panel ground.
    pub const DEFENSE: AnsiPalette = AnsiPalette {
        colors: [
            Rgb::hex(0x213338),
            Rgb::hex(0xff6159),
            Rgb::hex(0x4fd1a0),
            Rgb::hex(0xe8c468),
            Rgb::hex(0x3fb8e0),
            Rgb::hex(0x9d8cff),
            Rgb::hex(0x4fd1e0),
            Rgb::hex(0xa3b8bf),
            Rgb::hex(0x566c73),
            Rgb::hex(0xff8a7a),
            Rgb::hex(0x6fe3b8),
            Rgb::hex(0xf2d08a),
            Rgb::hex(0x6fd6f0),
            Rgb::hex(0xb8aaff),
            Rgb::hex(0x8ae6f0),
            Rgb::hex(0xd4e4e9),
        ],
        foreground: Rgb::hex(0xd4e4e9),
        background: Rgb::hex(0x0b1216),
        cursor: Rgb::hex(0x4fd1e0),
    };

    /// Cyber defense by day: the light theme's deep hues on its panel ground.
    pub const DEFENSE_LIGHT: AnsiPalette = AnsiPalette {
        colors: [
            Rgb::hex(0x30454c),
            Rgb::hex(0xc8322b),
            Rgb::hex(0x00805a),
            Rgb::hex(0x8a6a00),
            Rgb::hex(0x0b6f99),
            Rgb::hex(0x6650d6),
            Rgb::hex(0x007d8f),
            Rgb::hex(0xa9bcc2),
            Rgb::hex(0x5c7279),
            Rgb::hex(0xb9463d),
            Rgb::hex(0x0f9068),
            Rgb::hex(0xa07c00),
            Rgb::hex(0x08779e),
            Rgb::hex(0x7a66e0),
            Rgb::hex(0x008ca0),
            Rgb::hex(0xc3d1d6),
        ],
        foreground: Rgb::hex(0x0e2128),
        background: Rgb::hex(0xf6f9fa),
        cursor: Rgb::hex(0x007d8f),
    };

    /// A colour tube: warm white on near black, the defense colours a step brighter.
    pub const RETRO: AnsiPalette = AnsiPalette {
        colors: [
            Rgb::hex(0x1e2d33),
            Rgb::hex(0xff6b63),
            Rgb::hex(0x5df0b4),
            Rgb::hex(0xf0cf6e),
            Rgb::hex(0x4cc8ef),
            Rgb::hex(0xab9cff),
            Rgb::hex(0x5ee7f5),
            Rgb::hex(0xc0bdb0),
            Rgb::hex(0x646f6d),
            Rgb::hex(0xff9585),
            Rgb::hex(0x7ff5c8),
            Rgb::hex(0xf8dc94),
            Rgb::hex(0x80e4f7),
            Rgb::hex(0xc4b8ff),
            Rgb::hex(0x9cf0f8),
            Rgb::hex(0xebe4d4),
        ],
        foreground: Rgb::hex(0xebe4d4),
        background: Rgb::hex(0x080c10),
        cursor: Rgb::hex(0x5ee7f5),
    };
}

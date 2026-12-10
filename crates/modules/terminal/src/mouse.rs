//! Mouse reports in the two encodings a program can ask for.

/// The buttons a report names.
pub(crate) const LEFT: u8 = 0;
pub(crate) const DRAGGING: u8 = 32;
pub(crate) const WHEEL_UP: u8 = 64;
pub(crate) const WHEEL_DOWN: u8 = 65;

/// One mouse report at a cell, as the program asked to be told.
pub(crate) fn report(button: u8, cell: (usize, usize), pressed: bool, sgr: bool) -> Vec<u8> {
    let (col, row) = (cell.0 + 1, cell.1 + 1);
    if sgr {
        let end = match pressed {
            true => 'M',
            false => 'm',
        };
        return format!("\x1b[<{button};{col};{row}{end}").into_bytes();
    }
    let button = match pressed {
        true => button,
        false => 3,
    };
    x10(button, col, row)
}

/// The older encoding: one raw byte a coordinate, which cannot go past 223.
fn x10(button: u8, col: usize, row: usize) -> Vec<u8> {
    let byte = |one: usize| 32u8.saturating_add(one.min(223) as u8);
    vec![0x1b, b'[', b'M', 32 + button, byte(col), byte(row)]
}

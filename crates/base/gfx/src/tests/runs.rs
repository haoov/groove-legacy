//! A grid draws a run of text a stretch of one ink, cut where a glyph cannot share it.

use super::readback::headless;
use crate::{Cell, CellGrid, Color, Frame, Palette, Size, WIDE_SPACER};

const WINDOW: Size = Size {
    width: 400,
    height: 100,
};

/// The runs a frame holding one grid row draws, each piece `(text, ink)` written in turn.
fn runs(pieces: &[(&str, Color)]) -> usize {
    let mut grid = CellGrid::new(4.0, 4.0, 40, 1, 13.0, super::advance_cell(13.0));
    let mut col = 0;
    for (text, fg) in pieces {
        for ch in text.chars() {
            let bold = false;
            let bg = Color::TRANSPARENT;
            grid.set(
                col,
                0,
                Cell {
                    ch,
                    fg: *fg,
                    bg,
                    bold,
                },
            );
            col += 1;
        }
    }
    let mut frame = Frame::new(WINDOW, Palette::DEFENSE.base);
    frame.grid(grid);
    let mut renderer = headless(WINDOW);
    renderer.render(&frame).expect("a frame");
    renderer.text.drawn()
}

#[test]
fn a_row_draws_one_run_an_ink() {
    let p = Palette::DEFENSE;
    let row = [("cargo ", p.text), ("test ", p.green), ("-p ui", p.blue)];
    assert_eq!(runs(&row), 3);
}

#[test]
fn blanks_join_the_run_around_them_whatever_their_ink() {
    let p = Palette::DEFENSE;
    assert_eq!(runs(&[("one", p.text), ("  ", p.red), ("two", p.text)]), 1);
}

#[test]
fn a_glyph_the_mono_family_lacks_stands_alone() {
    let p = Palette::DEFENSE;
    assert_eq!(runs(&[("ab♞cd", p.text)]), 3);
}

#[test]
fn a_wide_character_stands_alone_on_its_two_cells() {
    let p = Palette::DEFENSE;
    let spacer = WIDE_SPACER.to_string();
    assert_eq!(
        runs(&[("a字", p.text), (&spacer, p.text), ("b", p.text)]),
        3
    );
}

#[test]
fn a_cell_off_the_glyph_advance_draws_a_run_a_character() {
    let mut grid = CellGrid::new(4.0, 4.0, 8, 1, 13.0, super::cell_of(13.5));
    grid.write(0, 0, "abc", Palette::DEFENSE.text, false);
    let mut frame = Frame::new(WINDOW, Palette::DEFENSE.base);
    frame.grid(grid);
    let mut renderer = headless(WINDOW);
    renderer.render(&frame).expect("a frame");
    assert_eq!(renderer.text.drawn(), 3);
}

#[test]
fn box_glyphs_draw_as_quads_and_cut_no_run_of_their_own() {
    let p = Palette::DEFENSE;
    assert_eq!(runs(&[("┃", p.blue), ("ok", p.text), ("┃", p.blue)]), 1);
}

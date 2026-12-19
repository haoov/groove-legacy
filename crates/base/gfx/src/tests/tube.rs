//! The colour tube: ink glows faintly past its edge, and every third row is dimmed.

use super::readback::headless;
use crate::{Color, Frame, Rect, Size};

const SIZE: Size = Size::new(64, 64);

fn inked(tube: bool) -> Frame {
    let mut frame = Frame::new(SIZE, Color::BLACK);
    frame.tube = tube;
    frame.quad(Rect::new(24.0, 0.0, 16.0, 64.0), Color::hex(0xd0d0d0));
    frame
}

#[test]
fn the_tube_glows_faintly_past_ink_and_dims_every_third_row() {
    let mut r = headless(SIZE);
    let plain = r.snapshot(&inked(false)).expect("plain");
    assert_eq!(
        plain.pixel(22, 31)[0],
        0,
        "nothing past the ink without the tube"
    );
    let tube = r.snapshot(&inked(true)).expect("tube");
    let glow = tube.pixel(22, 31)[0];
    assert!(glow > 0, "the ink glows past its edge");
    let (row, scan) = (tube.pixel(32, 30)[0], tube.pixel(32, 32)[0]);
    assert!(glow < row / 2, "the glow stays faint: {glow} against {row}");
    assert!(scan < row, "the third row is dimmed: {scan} against {row}");
}

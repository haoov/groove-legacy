//! What a frame costs the GPU. Run with
//! `cargo test --release -p groove-gfx perf -- --ignored --nocapture`.
#![allow(clippy::print_stdout)]

use std::time::Instant;

use crate::{Cell, CellGrid, Color, Fonts, Frame, Palette, Renderer, Size};

const RUNS: u32 = 20;

/// A terminal pane the size an agent runs in, its ink changing every `inked` cells.
fn grid((cols, rows): (usize, usize), at: usize, inked: usize) -> CellGrid {
    let mut grid = CellGrid::new(0.0, 0.0, cols, rows, 13.0, super::advance_cell(13.0));
    let text = "the agent said something about a file and then said it again";
    let p = Palette::DEFENSE;
    let inks = [
        p.text, p.red, p.green, p.yellow, p.blue, p.peach, p.teal, p.subtext0,
    ];
    for row in 0..rows {
        for col in 0..cols {
            let ch = text.as_bytes()[(row * cols + col + at) % text.len()] as char;
            let fg = inks[(col / inked) % inks.len()];
            let (bg, bold) = (Color::TRANSPARENT, false);
            grid.set(col, row, Cell { ch, fg, bg, bold });
        }
    }
    grid
}

#[test]
#[ignore]
fn time_a_terminal_grid() {
    let size = Size::new(2400, 1600);
    let mut renderer = Renderer::headless(size, Fonts::embedded()).expect("a GPU adapter");
    for (cols, rows, inked) in [(80, 24, 400), (120, 40, 400), (200, 60, 400), (200, 60, 10)] {
        let steady = || {
            let mut frame = Frame::new(size, Palette::DEFENSE.base);
            frame.grid(grid((cols, rows), 0, inked));
            frame
        };
        renderer.render(&steady()).expect("the first frame");
        let started = Instant::now();
        for at in 0..RUNS {
            let mut frame = Frame::new(size, Palette::DEFENSE.base);
            frame.grid(grid((cols, rows), at as usize, inked));
            renderer.render(&frame).expect("a frame of output");
        }
        let moving = started.elapsed() / RUNS;
        let started = Instant::now();
        for _ in 0..RUNS {
            renderer.render(&steady()).expect("a still frame");
        }
        let still = started.elapsed() / RUNS;
        let cells = cols * rows;
        let ink = if inked < cols {
            "an ink every 10 cells"
        } else {
            "one ink"
        };
        println!(
            "{cols}x{rows} ({cells} cells, {ink}): {moving:?} a frame moving, {still:?} still"
        );
    }
}

/// The CPU half of a frame: runs placed against one area a character, as the cell grid drew before.
#[test]
#[ignore]
fn time_preparing_a_terminal_grid() {
    let size = Size::new(2400, 1600);
    let mut renderer = Renderer::headless(size, Fonts::embedded()).expect("a GPU adapter");
    for (cols, rows, inked) in [(80, 24, 10), (200, 60, 400), (200, 60, 10)] {
        for (name, cell) in [
            ("runs", super::advance_cell(13.0)),
            ("a character an area", super::cell_of(13.0)),
        ] {
            let mut frame = Frame::new(size, Palette::DEFENSE.base);
            let mut one = grid((cols, rows), 0, inked);
            one.cell = cell;
            frame.grid(one);
            renderer.prepare(&frame).expect("the first prepare");
            let started = Instant::now();
            for _ in 0..RUNS {
                renderer.prepare(&frame).expect("a prepare");
            }
            let took = started.elapsed() / RUNS;
            println!(
                "{cols}x{rows} ink every {inked}: {name} {took:?}, {} areas",
                renderer.text.drawn()
            );
        }
    }
}

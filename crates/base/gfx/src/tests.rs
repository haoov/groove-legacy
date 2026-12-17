mod cache;
mod glass;
mod golden;
mod perf;
mod pure;
mod readback;
mod rounded;

/// The mono cell at `size`, on whole pixels.
fn cell_of(size: f32) -> crate::CellSize {
    crate::CellSize {
        width: crate::Fonts::embedded().advance(size).round(),
        height: (size * 1.35).round(),
    }
}

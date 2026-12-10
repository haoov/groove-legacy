//! A rect split into boxes top to bottom or left to right, one for each spec.

use groove_gfx::Rect;

use super::{Boxes, Node, Spec};

/// `rect` laid out top to bottom, one box for each spec.
pub fn column_in<const N: usize>(rect: Rect, specs: [Spec; N]) -> [Rect; N] {
    split(rect, specs, Boxes::column)
}

/// `rect` laid out top to bottom, one box for each of as many specs as the view has.
pub fn column_of(rect: Rect, specs: &[Spec]) -> Vec<Rect> {
    let mut boxes = Boxes::new();
    let nodes: Vec<Node> = specs.iter().map(|spec| boxes.leaf(*spec)).collect();
    let root = boxes.column(Spec::default(), &nodes);
    boxes.place(root, rect);
    nodes.iter().map(|node| boxes.rect(*node)).collect()
}

/// A box for each spec from the top of `rect`, then the room left under them.
pub fn stack(rect: Rect, specs: &[Spec]) -> (Vec<Rect>, Rect) {
    let mut all = specs.to_vec();
    all.push(Spec::fill());
    let mut rects = column_of(rect, &all);
    let rest = rects.pop().unwrap_or_default();
    (rects, rest)
}

/// Up to `count` rows `tall` from the top of `rect`, as many as fit whole, then the room left.
pub fn fitting(rect: Rect, tall: f32, count: usize) -> (Vec<Rect>, Rect) {
    let fit = if tall > 0.0 {
        (rect.h / tall).floor().max(0.0) as usize
    } else {
        count
    };
    stack(rect, &vec![Spec::tall(tall); count.min(fit)])
}

/// `rect` laid out left to right, one box for each spec.
pub fn row_in<const N: usize>(rect: Rect, specs: [Spec; N]) -> [Rect; N] {
    split(rect, specs, Boxes::row)
}

fn split<const N: usize>(
    rect: Rect,
    specs: [Spec; N],
    parent: fn(&mut Boxes, Spec, &[Node]) -> Node,
) -> [Rect; N] {
    let mut boxes = Boxes::new();
    let nodes = specs.map(|spec| boxes.leaf(spec));
    let root = parent(&mut boxes, Spec::default(), &nodes);
    boxes.place(root, rect);
    nodes.map(|node| boxes.rect(node))
}

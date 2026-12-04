//! A chart: lines over a time window, their axes, marks standing on the time axis, a cursor.

mod axes;

pub use axes::short;

use groove_gfx::Rect;

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;
use crate::text::row;

/// The fewest rows a chart's card stands.
pub const CARD_ROWS: u8 = 12;

/// One line: its points in seconds, its colour.
pub struct Drawn<'a> {
    pub points: &'a [(i64, f64)],
    pub role: Role,
}

/// What a chart draws, every line on one time window.
pub struct Plot<'a> {
    pub window: (i64, i64),
    pub lines: &'a [Drawn<'a>],
    /// Moments standing on the time axis, each in its colour.
    pub marks: &'a [(i64, Role)],
    /// The moment the shared cursor stands on.
    pub cursor: Option<i64>,
    /// The one line drawn bold, the others dimmed.
    pub lit: Option<usize>,
}

/// How far a line not lit fades.
const DIMMED: u8 = 60;

/// Draws `plot` in `rect`; the area the lines stand in, which maps a pointer to a moment.
pub fn plot<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, plot: &Plot<'_>) -> Rect {
    let scale = axes::Scale::of(plot.lines);
    let area = axes::draw(ctx, rect, plot.window, &scale);
    ctx.clipped(area, |ctx| {
        marks(ctx, area, plot);
        for (at, line) in plot.lines.iter().enumerate() {
            let lit = plot.lit.map(|one| one == at);
            drawn(ctx, area, (plot.window, &scale), (line, lit));
        }
    });
    if let Some(at) = plot.cursor {
        cursor(ctx, area, (plot.window, &scale), at, plot);
    }
    area
}

/// The moment `x` stands on in `area`.
pub fn moment(area: Rect, window: (i64, i64), x: f32) -> i64 {
    let share = ((x - area.x) / area.w.max(1.0)).clamp(0.0, 1.0);
    window.0 + ((window.1 - window.0) as f32 * share).round() as i64
}

fn x_of(area: Rect, (from, to): (i64, i64), at: i64) -> f32 {
    area.x + area.w * (at - from) as f32 / (to - from).max(1) as f32
}

fn drawn<A: App>(
    ctx: &mut Ctx<'_, A>,
    area: Rect,
    (window, scale): ((i64, i64), &axes::Scale),
    (line, lit): (&Drawn<'_>, Option<bool>),
) {
    let width = match lit {
        Some(true) => ctx.tokens.hairline * 2.0 + ctx.tokens.hairline,
        _ => ctx.tokens.hairline * 2.0,
    };
    let color = match lit {
        Some(false) => ctx.styles.color(line.role).with_alpha(DIMMED),
        _ => ctx.styles.color(line.role),
    };
    let point = |(at, value): &(i64, f64)| (x_of(area, window, *at), scale.y(area, *value));
    let mut points = line.points.iter().map(point);
    let Some(mut from) = points.next() else {
        return;
    };
    for to in points {
        ctx.segment(from, to, width, color);
        from = to;
    }
}

/// Each mark a dashed rule across the area and a dot at its foot.
fn marks<A: App>(ctx: &mut Ctx<'_, A>, area: Rect, plot: &Plot<'_>) {
    let (dash, line) = (ctx.tokens.xs, ctx.tokens.hairline);
    for (at, role) in plot.marks {
        let color = ctx.styles.color(*role);
        if !(plot.window.0..=plot.window.1).contains(at) {
            continue;
        }
        let x = x_of(area, plot.window, *at).round();
        let mut y = area.y;
        while y < area.bottom() {
            let tall = dash.min(area.bottom() - y);
            ctx.quad(
                Rect::new(x, y, line, tall),
                color.with_alpha(axes::MARK_ALPHA),
            );
            y += dash * 2.0;
        }
        let dot = ctx.tokens.xs * 2.0;
        let foot = Rect::new(x - dot / 2.0, area.bottom() - dot, dot, dot);
        crate::shape::circle(ctx, foot, color);
    }
}

fn cursor<A: App>(
    ctx: &mut Ctx<'_, A>,
    area: Rect,
    (window, scale): ((i64, i64), &axes::Scale),
    at: i64,
    plot: &Plot<'_>,
) {
    let x = x_of(area, window, at).round();
    let text = ctx.styles.color(Role::Muted);
    ctx.quad(Rect::new(x, area.y, ctx.tokens.hairline, area.h), text);
    let dot = ctx.tokens.xs * 2.0;
    for line in plot.lines {
        let before = line.points.iter().take_while(|(t, _)| *t <= at).last();
        if let Some((_, value)) = before {
            let y = scale.y(area, *value);
            let ring = Rect::new(x - dot / 2.0, y - dot / 2.0, dot, dot);
            crate::shape::circle(ctx, ring, ctx.styles.color(line.role));
        }
    }
}

/// What the cursor at `at` reads in `area`, a line each, on glass over everything drawn so far.
pub fn cursor_tip<A: App>(
    ctx: &mut Ctx<'_, A>,
    (area, window): (Rect, (i64, i64)),
    at: i64,
    lines: &[(String, String, Role)],
) {
    if !lines.is_empty() {
        tip(ctx, area, x_of(area, window, at).round(), lines);
    }
}

/// The cursor's values on glass beside it, on the side with room.
fn tip<A: App>(ctx: &mut Ctx<'_, A>, area: Rect, x: f32, lines: &[(String, String, Role)]) {
    let (name, value) = (ctx.styles.small(Role::Faint), ctx.styles.small(Role::Text));
    let (pad, gap, line) = (ctx.tokens.sm, ctx.tokens.md, ctx.tokens.row);
    let swatch = ctx.tokens.sm;
    let mut wide: f32 = 0.0;
    for (said, read, _) in lines {
        let one = ctx.measure(said, &name) + gap + ctx.measure(read, &value);
        wide = wide.max(one);
    }
    let wide = wide + swatch + ctx.tokens.xs + pad * 2.0;
    let tall = line * lines.len() as f32 + pad * 2.0;
    let left = match x + gap + wide <= area.right() {
        true => x + gap,
        false => x - gap - wide,
    };
    let room = Rect::new(left, area.y + ctx.tokens.xs, wide, tall);
    ctx.layer();
    crate::widgets::Pane::new()
        .depth(crate::widgets::Depth::Floating)
        .draw(ctx, room);
    for (at, (said, read, role)) in lines.iter().enumerate() {
        let band = Rect::new(
            room.x + pad,
            room.y + pad + line * at as f32,
            wide - pad * 2.0,
            line,
        );
        let bar = ctx.tokens.hairline * 2.0;
        ctx.quad(
            Rect::new(band.x, band.y + (line - bar) / 2.0, swatch, bar),
            ctx.styles.color(*role),
        );
        let after = swatch + ctx.tokens.xs;
        row(ctx, band, after, said, name);
        let right = band.w - ctx.measure(read, &value);
        row(ctx, band, right, read, value);
    }
}

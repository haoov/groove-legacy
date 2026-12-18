//! The one ground of every panel and card, and the side a thing stands at.

use groove_gfx::{Color, Rect};

use crate::base::ctx::{App, Ctx};
use crate::base::style::Role;
use crate::shape::{from_top, hairline};
use crate::widgets::panel_head;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Where a pane's content comes from: Groove's own, the agent's, or the forge's.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Origin {
    #[default]
    Groove,
    Agent,
    Forge,
}

impl Origin {
    fn role(self) -> Option<Role> {
        match self {
            Origin::Groove => None,
            Origin::Agent => Some(Role::Accent),
            Origin::Forge => Some(Role::Attention),
        }
    }
}

/// How a pane stands: glass on the ground, glass floating over the work, or set into a pane.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Depth {
    #[default]
    Raised,
    Floating,
    Sunk,
    /// Opaque and shaded, over the work.
    Solid,
    /// No ground, only its edge.
    Bare,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Pane {
    origin: Origin,
    depth: Depth,
    head: Option<bool>,
    tall: Option<f32>,
    edged: Option<bool>,
    ringed: Option<Role>,
}

#[derive(Debug, Clone, Copy)]
pub struct Paned {
    pub rect: Rect,
    pub head: Option<Rect>,
    pub room: Rect,
}

impl Pane {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn origin(mut self, origin: Origin) -> Self {
        self.origin = origin;
        self
    }

    pub fn depth(mut self, depth: Depth) -> Self {
        self.depth = depth;
        self
    }

    /// A head band a bar tall across the top, ruled off under it while `shown`.
    pub fn headed(mut self, shown: bool) -> Self {
        self.head = Some(shown);
        self
    }

    /// The edge drawn whatever the depth, in the focus colour while `focused`.
    pub fn edged(mut self, focused: bool) -> Self {
        self.edged = Some(focused);
        self
    }

    /// The edge drawn in `role`'s band edge, focused or not.
    pub fn ringed(mut self, role: Role) -> Self {
        self.ringed = Some(role);
        self
    }

    pub fn is_solid(&self) -> bool {
        self.depth == Depth::Solid
    }

    /// The head band `tall` high instead of a bar.
    pub fn head_tall(mut self, tall: f32) -> Self {
        self.tall = Some(tall);
        self
    }

    pub fn draw<A: App>(self, ctx: &mut Ctx<'_, A>, rect: Rect) -> Paned {
        ground(ctx, rect, self.origin, self.depth);
        let ringed = self.depth != Depth::Floating || self.origin.role().is_some();
        let color = match (self.ringed, self.edged) {
            (Some(role), _) => Some(ctx.styles.band_edge(role)),
            (None, Some(true)) => Some(ctx.styles.focus()),
            (None, Some(false)) => Some(edge(ctx, self.origin)),
            (None, None) => ringed.then(|| edge(ctx, self.origin)),
        };
        let mut room = rect;
        if let Some(color) = color {
            ctx.ring(rect, color, ctx.tokens.glass_round, ctx.tokens.hairline);
            room = rect.pad(groove_gfx::Edges::all(ctx.tokens.hairline));
        }
        let head = self.head.map(|shown| {
            let top = from_top(&mut room, self.tall.unwrap_or(ctx.tokens.bar), 0.0);
            head(ctx, top, self.origin, shown);
            top
        });
        Paned { rect, head, room }
    }
}

fn ground<A: App>(ctx: &mut Ctx<'_, A>, rect: Rect, origin: Origin, depth: Depth) {
    let round = ctx.tokens.glass_round;
    let role = origin.role();
    match (depth, role) {
        (Depth::Raised, None) => ctx.rounded(rect, ctx.styles.pane(), round),
        (Depth::Raised, Some(role)) => {
            ctx.rounded(rect, ctx.styles.pane(), round);
            ctx.rounded(rect, ctx.styles.body_tint(role), round);
        }
        (Depth::Floating, _) => ctx.glass(rect, round, ctx.styles.glass()),
        (Depth::Sunk, None) => ctx.rounded(rect, ctx.styles.band(), round),
        (Depth::Sunk, Some(_)) | (Depth::Bare, _) => {}
        (Depth::Solid, _) => {
            let shade = Rect::new(rect.x, rect.y + ctx.tokens.sm, rect.w, rect.h);
            ctx.shadow(shade, ctx.styles.shadow(), ctx.tokens.md);
            ctx.rounded(rect, ctx.styles.band(), round);
        }
    }
    match (depth, role) {
        (Depth::Floating, Some(role)) => ctx.rounded(rect, ctx.styles.band_tint(role), round),
        (Depth::Sunk, Some(role)) => ctx.rounded(rect, ctx.styles.row_tint(role), round),
        _ => {}
    }
}

fn head<A: App>(ctx: &mut Ctx<'_, A>, top: Rect, origin: Origin, shown: bool) {
    let Some(role) = origin.role() else {
        return panel_head(ctx, top, !shown);
    };
    let tint = ctx.styles.band_tint(role);
    ctx.rounded(top, tint, ctx.tokens.glass_round);
    if shown {
        hairline(ctx, top, ctx.styles.band_edge(role));
    }
}

fn edge<A: App>(ctx: &Ctx<'_, A>, origin: Origin) -> Color {
    match origin.role() {
        Some(role) => ctx.styles.band_edge(role),
        None => ctx.styles.panel_edge(),
    }
}

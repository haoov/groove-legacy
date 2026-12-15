use std::borrow::Cow;

use groove_gfx::{Rect, TextStyle};

use crate::base::ctx::{App, Ctx};
use crate::base::mark::Mark;
use crate::base::style::Role;
use crate::text::row;
use crate::widgets::{Button, Text};

/// One tab: a mono word, `[` `]` in the accent around it while selected.
pub struct Tab<'a, T> {
    pub label: &'a str,
    pub target: T,
    pub selected: bool,
    pub text: Text,
    /// The label's role while another tab is up.
    pub quiet: Role,
    pub tight: bool,
    pub close: Option<(Mark, T)>,
    /// The errors and warnings of the file it holds.
    pub tally: Option<(u32, u32)>,
    /// Its label in the middle of a box wider than it.
    pub centred: bool,
    pub mark: Option<Mark>,
    /// The label as given: a name, never uppercased.
    pub cased: bool,
}

impl<'a, T: Clone + PartialEq> Tab<'a, T> {
    pub fn new(label: &'a str, target: T, selected: bool) -> Self {
        Self {
            label,
            target,
            selected,
            text: Text::Label,
            quiet: Role::Faint,
            tight: false,
            close: None,
            tally: None,
            centred: false,
            mark: None,
            cased: false,
        }
    }

    /// The label as given, for a name: a file, a terminal, an object, a container.
    pub fn keep_case(mut self) -> Self {
        self.cased = true;
        self
    }

    /// The label as it reads: a word in capitals, a name as given.
    fn shown(&self) -> Cow<'a, str> {
        match self.cased {
            true => Cow::Borrowed(self.label),
            false => Cow::Owned(self.label.to_uppercase()),
        }
    }

    pub fn text(mut self, text: Text) -> Self {
        self.text = text;
        self
    }

    pub fn quiet(mut self, role: Role) -> Self {
        self.quiet = role;
        self
    }

    /// The small padding, for tabs set in a header's end.
    pub fn tight(mut self) -> Self {
        self.tight = true;
        self
    }

    pub fn tally(mut self, tally: Option<(u32, u32)>) -> Self {
        self.tally = tally;
        self
    }

    pub fn close(mut self, mark: Mark, target: T) -> Self {
        self.close = Some((mark, target));
        self
    }

    /// Stands at the left of `room`, which gives up its box and `gap`.
    pub fn left<A: App<Target = T>>(self, ctx: &mut Ctx<'_, A>, room: &mut Rect, gap: f32) -> Rect {
        let slot = crate::shape::stand(room, self.width(ctx), gap, crate::widgets::Side::Left);
        self.draw(ctx, slot);
        slot
    }

    /// Stands at the right of `room`, which gives up its box and `gap`.
    pub fn right<A: App<Target = T>>(
        self,
        ctx: &mut Ctx<'_, A>,
        room: &mut Rect,
        gap: f32,
    ) -> Rect {
        let slot = crate::shape::stand(room, self.width(ctx), gap, crate::widgets::Side::Right);
        self.draw(ctx, slot);
        slot
    }

    fn pad<A: App<Target = T>>(&self, ctx: &Ctx<'_, A>) -> f32 {
        match (self.tight, self.text) {
            (true, _) => 0.0,
            (false, Text::Body) => ctx.tokens.sm,
            (false, _) => ctx.tokens.xs,
        }
    }

    fn style<A: App<Target = T>>(&self, ctx: &Ctx<'_, A>) -> TextStyle {
        let role = if self.selected {
            Role::Text
        } else {
            self.quiet
        };
        ctx.styles.label(role)
    }

    pub fn width<A: App<Target = T>>(&self, ctx: &mut Ctx<'_, A>) -> f32 {
        let closing = match self.close {
            Some(_) => ctx.tokens.small + ctx.tokens.sm * 2.0,
            None => 0.0,
        };
        let tallied = self
            .tally
            .map_or(0.0, |tally| crate::widgets::faults_room(ctx, tally));
        let style = self.style(ctx);
        let (lead, cell) = (self.lead(ctx), ctx.measure("[", &style));
        ctx.measure(&self.shown(), &style) + (self.pad(ctx) + cell) * 2.0 + closing + tallied + lead
    }

    /// The room the mark takes before the label, its gap included.
    fn lead<A: App<Target = T>>(&self, ctx: &Ctx<'_, A>) -> f32 {
        match (self.mark, self.label.is_empty()) {
            (None, _) => 0.0,
            (Some(_), true) => ctx.tokens.icon,
            (Some(_), false) => ctx.tokens.icon + ctx.tokens.xs,
        }
    }

    fn draw<A: App<Target = T>>(self, ctx: &mut Ctx<'_, A>, box_: Rect) {
        let pill = segment(ctx, box_, self.text == Text::Body);
        if ctx.interact(pill, self.target.clone()) && !self.selected {
            let lit = ctx.styles.glass_hover();
            ctx.quad(pill, lit);
        }
        let (style, pad, lead) = (self.style(ctx), self.pad(ctx), self.lead(ctx));
        let cell = ctx.measure("[", &style);
        let shown = self.shown();
        let mut end = pill;
        if let Some((mark, target)) = self.close {
            Button::icon(mark, 0, target, Role::Faint).right(ctx, &mut end, 0.0);
        }
        if let Some(tally) = self.tally {
            crate::widgets::faults(ctx, &mut end, tally);
        }
        let label = crate::text::elide(
            ctx,
            &shown,
            &style,
            (end.w - (pad + cell) * 2.0 - lead).max(0.0),
        );
        let wide = ctx.measure(&label, &style);
        let pad = match self.centred {
            true => ((end.w - lead - wide) / 2.0 - cell).max(pad),
            false => pad,
        };
        if let Some(mark) = self.mark {
            let at = crate::shape::box_in(pill, pill.x + pad + cell, ctx.tokens.icon);
            ctx.icon(at, mark, 0, style.color);
        }
        row(ctx, pill, pad + cell + lead, &label, style);
        if self.selected {
            let held = ctx.styles.label(Role::Accent);
            row(ctx, pill, pad, "[", held);
            row(ctx, pill, pad + cell + lead + wide, "]", held);
        }
    }
}

/// The same, each tab with its mark before its label, the set filling `rect` in one box.
pub fn marked_glass_tabs<A: App>(
    ctx: &mut Ctx<'_, A>,
    rect: Rect,
    tabs: &[(Option<Mark>, &str, A::Target)],
    selected: usize,
) -> Vec<Rect> {
    let mut room = rect.pad(groove_gfx::Edges::across(ctx.tokens.sm, ctx.tokens.sm));
    let made: Vec<Tab<'_, A::Target>> = tabs
        .iter()
        .enumerate()
        .map(|(i, (mark, label, target))| {
            let mut tab = Tab::new(label, target.clone(), i == selected);
            tab.centred = true;
            tab.mark = *mark;
            tab
        })
        .collect();
    let natural: Vec<f32> = made.iter().map(|tab| tab.width(ctx)).collect();
    let wide = shares(&natural, room.w.max(0.0));
    let slots: Vec<Rect> = wide
        .iter()
        .map(|wide| crate::shape::from_left(&mut room, *wide, 0.0))
        .collect();
    for (tab, slot) in made.into_iter().zip(&slots) {
        tab.draw(ctx, *slot);
    }
    slots
}

/// A set of tabs edge to edge, standing at `side` of `room`, which gives up
/// the box and `gap`. Returns the box.
pub fn tab_group<A: App>(
    ctx: &mut Ctx<'_, A>,
    room: &mut Rect,
    tabs: Vec<Tab<'_, A::Target>>,
    (side, gap): (crate::widgets::Side, f32),
) -> Rect {
    let wide: Vec<f32> = tabs.iter().map(|tab| tab.width(ctx)).collect();
    let total: f32 = wide.iter().sum();
    let whole = crate::shape::stand(room, total, gap, side);
    let mut lay = whole;
    for (tab, wide) in tabs.into_iter().zip(wide) {
        let slot = crate::shape::from_left(&mut lay, wide, 0.0);
        tab.draw(ctx, slot);
    }
    whole
}

/// The band a tab stands in inside its box, in the middle: a little under a row, or under a bar.
fn segment<A: App>(ctx: &Ctx<'_, A>, box_: Rect, big: bool) -> Rect {
    let tall = match big {
        true => ctx.tokens.bar - ctx.tokens.sm,
        false => ctx.tokens.row - ctx.tokens.xs,
    };
    let tall = tall.min(box_.h);
    crate::shape::band(box_, (box_.h - tall) / 2.0, tall)
}

/// Each width grown by an even share of the room left, or shrunk in proportion when none is.
fn shares(natural: &[f32], room: f32) -> Vec<f32> {
    let total: f32 = natural.iter().sum();
    if total <= room {
        let extra = (room - total) / natural.len().max(1) as f32;
        return natural.iter().map(|one| one + extra).collect();
    }
    natural
        .iter()
        .map(|one| one * room / total.max(1.0))
        .collect()
}

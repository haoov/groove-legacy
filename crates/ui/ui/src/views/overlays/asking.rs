//! What is asked before a write or a loss, in a popup in the middle of the window: the act and
//! what it acts on, what it sets, then its answers.

use groove_controllers::AppState;
use groove_gfx::{Edges, Rect};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, column_in, stack};
use groove_ui_kit::shape::top_rule;
use groove_ui_kit::text::Label;
use groove_ui_kit::widgets::{Button, Depth, Pane, Toggle, answer, cap, focus_ring, modal};

use crate::Asking;
use crate::ctx::Ctx;
use crate::hit::Target;
use crate::views::session::resources::{Write, Written};

/// The popup's words: the act, what it acts on and where, a line on what follows, the answer.
struct Words {
    act: &'static str,
    object: String,
    place: String,
    said: Option<String>,
    yes: String,
    bad: bool,
    sets: Option<Sets>,
}

/// What the popup sets before it is answered.
enum Sets {
    Count(u32),
    Prune(bool),
}

fn asked(app: &AppState, ask: &Asking) -> Words {
    let lost = |act, object: &str, said: &str, yes: &str| Words {
        act,
        object: object.to_string(),
        place: String::new(),
        said: Some(said.to_string()),
        yes: yes.to_string(),
        bad: true,
        sets: None,
    };
    match ask {
        Asking::Tab(path) => {
            let name = crate::views::name_of(path);
            lost("close", name, "Its unsaved edits are lost.", "Discard")
        }
        Asking::Path(path) => lost("delete", path, "Everything under it goes too.", "Delete"),
        Asking::Row(written) => row(app, written),
        Asking::TurnOff(source) => lost(
            "turn off",
            source.label(),
            "Its token and names go.",
            "Turn off",
        ),
        Asking::Unshare => {
            let url = app.config.shared().map_or("", |one| one.url.as_str());
            lost("stop sharing", url, "Its copy goes.", "Stop sharing")
        }
        Asking::DeleteSkill(id) => lost("delete", id, "Its file goes.", "Delete"),
    }
}

fn row(app: &AppState, written: &Written) -> Words {
    let link = &written.link;
    let place = match &link.namespace {
        Some(namespace) => format!("{} · {namespace}", link.context),
        None => link.context.clone(),
    };
    let asked = Words {
        act: written.write.act(),
        object: format!("{}/{}", link.kind.kind.to_lowercase(), link.name),
        place,
        said: None,
        yes: String::new(),
        bad: false,
        sets: None,
    };
    match written.write {
        Write::Scale(count) => Words {
            yes: format!("Scale to {count}"),
            sets: Some(Sets::Count(count)),
            ..asked
        },
        Write::Sync { prune } => Words {
            act: "sync",
            said: Some(counted(app, written)),
            yes: if prune { "Sync and prune" } else { "Sync" }.to_string(),
            bad: prune,
            sets: Some(Sets::Prune(prune)),
            ..asked
        },
        Write::Delete => Words {
            yes: "Delete".to_string(),
            bad: true,
            ..asked
        },
        Write::Restart => Words {
            yes: "Restart".to_string(),
            ..asked
        },
        Write::Refresh { .. } => Words {
            yes: "Refresh".to_string(),
            ..asked
        },
    }
}

/// `2 out of sync · 1 to prune`; one resource when a row of the Application asks.
fn counted(app: &AppState, written: &Written) -> String {
    if !written.resources.is_empty() {
        return format!("{} resource of the Application.", written.resources.len());
    }
    let part = written.link.read(app).and_then(|one| one.app.as_deref());
    let Some(part) = part else {
        return "The whole Application.".to_string();
    };
    let all = &part.resources;
    let drifted = all.iter().filter(|one| one.out_of_sync() && !one.prune);
    let gone = all.iter().filter(|one| one.prune).count();
    format!("{} out of sync · {gone} to prune", drifted.count())
}

/// The popup in the middle of the window, the window dimmed under it.
pub fn draw(ctx: &mut Ctx, app: &AppState, ask: &Asking) {
    let asked = asked(app, ask);
    let (bar, row, sm) = (ctx.tokens.bar, ctx.tokens.row, ctx.tokens.sm);
    let lines = usize::from(asked.said.is_some()) + usize::from(asked.sets.is_some());
    let headed = match asked.place.is_empty() {
        true => bar,
        false => row * 2.0 + ctx.tokens.xs * 2.0,
    };
    let height = headed + bar + row * lines as f32 + sm * 2.0;
    let wide = wide(ctx, &asked).min(ctx.window.w);
    let top = ((ctx.window.h - height) / 2.0).max(0.0);
    let pane = Pane::new()
        .depth(Depth::Floating)
        .head_tall(headed)
        .headed(true);
    let paned = modal(ctx, (wide, height), top, pane);
    ctx.hit(paned.rect, Target::Popup);
    focus_ring(ctx, paned.rect);
    let role = if asked.bad {
        Role::Bad
    } else {
        Role::Attention
    };
    head(ctx, paned.head.unwrap_or_default(), &asked, role);
    let tall = |height: f32| Spec::default().height(height);
    let [_, body, _, foot] = column_in(paned.room, [tall(sm), Spec::fill(), tall(sm), tall(bar)]);
    top_rule(ctx, foot, ctx.styles.panel_edge());
    let room = body.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    let mut lines = stack(room, &[Spec::tall(row); 2]).0.into_iter();
    if let Some(said) = &asked.said {
        let line = lines.next().unwrap_or_default();
        Label::new(said, ctx.styles.body(Role::Muted)).draw(ctx, line);
    }
    if let Some(sets) = &asked.sets {
        let line = lines.next().unwrap_or_default();
        set(ctx, line, sets);
    }
    let mut acts = foot.pad(Edges::across(ctx.tokens.md, ctx.tokens.md));
    answers(ctx, &mut acts, &asked, role);
}

/// As wide as a modal, wider when the act and its object need more.
fn wide(ctx: &mut Ctx, asked: &Words) -> f32 {
    let act = ctx.measure(&asked.act.to_uppercase(), &ctx.styles.tag(Role::Text));
    let object = ctx.measure(&asked.object, &ctx.styles.code(Role::Text));
    let place = ctx.measure(&asked.place, &ctx.styles.log(Role::Ghost));
    let md = ctx.tokens.md;
    let needed = (act + ctx.tokens.sm + object).max(place) + md * 2.0 + md;
    ctx.tokens.modal.max(needed)
}

/// `SCALE deployment/api`, then its context and namespace under it.
fn head(ctx: &mut Ctx, top: Rect, asked: &Words, role: Role) {
    let inner = top.pad(Edges::xy(ctx.tokens.md, ctx.tokens.xs));
    let line = |height: f32| Spec::default().height(height);
    let row = ctx.tokens.row;
    let [first, second] = match asked.place.is_empty() {
        true => [inner, Rect::default()],
        false => column_in(inner, [line(row), line(row)]),
    };
    let mut first = first;
    cap(ctx, &mut first, asked.act, role);
    Label::new(&asked.object, ctx.styles.code(Role::Text)).draw(ctx, first);
    if !asked.place.is_empty() {
        Label::new(&asked.place, ctx.styles.log(Role::Ghost)).draw(ctx, second);
    }
}

/// The answer on Enter at the right, Keep on Escape before it; a loss answers in red.
fn answers(ctx: &mut Ctx, acts: &mut Rect, asked: &Words, role: Role) {
    answer(
        ctx,
        acts,
        (&asked.yes, "ENTER"),
        (Target::Confirm, Some(role)),
    );
    answer(ctx, acts, ("Keep", "ESC"), (Target::Cancel, None));
}

/// A scale's count between its steps, or a sync's prune.
fn set(ctx: &mut Ctx, mut line: Rect, sets: &Sets) {
    let (sm, raised) = (ctx.tokens.sm, ctx.styles.panel_head());
    match *sets {
        Sets::Count(count) => {
            Label::new("Replicas", ctx.styles.body(Role::Muted)).left(ctx, &mut line, sm);
            Button::new("+", Target::Step(1), Role::Muted, raised).right(ctx, &mut line, sm);
            let shown = count.to_string();
            Label::new(&shown, ctx.styles.code(Role::Text)).right(ctx, &mut line, sm);
            if count > 0 {
                let less = Button::new("−", Target::Step(-1), Role::Muted, raised);
                less.right(ctx, &mut line, sm);
            }
        }
        Sets::Prune(prune) => {
            let toggle = Toggle::new(prune, Target::ArgoPrune);
            let toggle = toggle.label("Prune what left the sources").role(Role::Bad);
            toggle.left(ctx, &mut line, 0.0);
        }
    }
}

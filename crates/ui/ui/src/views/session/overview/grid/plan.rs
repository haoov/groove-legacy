//! The plan's rows: its rule, RESUME's summary, the meter, a row each step, the row that adds one.

use groove_types::{Author, Plan};
use groove_ui_kit::base::style::Role;

use super::{INSET, Out, PLAN};
use crate::hit::Target;
use crate::views::grid::{Face, Fold, Row, Since, Span};
use crate::views::session::plan::{self, Act, Planning};

/// What `PLAN` asks before RESUME has summed the session up.
pub(crate) const ASK: &str =
    "UPDATE asks the agent where the session stands and to update the plan.";

pub(super) fn rows(out: &mut Out, open: bool) {
    let seen = out.seen;
    let plan = &seen.open.plan;
    let fold = Fold::carded(state(plan), Role::Accent, (PLAN, open)).ended(acts(seen.open));
    out.folded(fold, seen.cols, |out| {
        out.item("summary");
        match &plan.summary {
            Some(one) => {
                out.prose(&one.text, Role::Text);
                out.push(summed(plan));
            }
            None => out.push(words(ASK, Role::Faint)),
        }
        out.push(meter(plan, seen.cols));
        for one in &plan.steps {
            out.item(("step", one.id));
            out.push(plan::step(one, seen.planning, INSET));
        }
        let adding = seen.planning.filter(|one| one.step.is_none());
        out.item("add");
        out.push(add(adding));
    });
    out.item("end");
    out.push(Row::blank());
}

fn words<'a>(text: &'a str, role: Role) -> Row<'a> {
    let mut row = Row::blank();
    row.to(INSET).push(Span::thin(text, role));
    row
}

/// `writing…`, `+ add` and `update` at the rule's end.
fn acts<'a>(open: &groove_controllers::session_service::Open) -> Vec<Span<'a>> {
    let mut out = Vec::new();
    if open.resuming {
        out.push(Span::thin("writing…  ", Role::Accent));
    }
    out.push(Span::thin("+ add", Role::Muted).on(Target::Plan(Act::Add)));
    out.push(Span::gap(2));
    let ask = Target::Resume(open.session.id.clone());
    out.push(Span::named("update", Role::Accent).on(ask));
    out
}

/// `PLAN · 4 of 9 · edited by the agent 1m ago`, as much of it as there is.
fn state<'a>(plan: &Plan) -> Vec<Span<'a>> {
    let mut out = String::from("PLAN");
    if let Some(progress) = plan::progress(plan) {
        out.push_str(&format!(" · {progress}"));
    }
    let Some((by, at)) = plan.edited else {
        return vec![Span::named(out, Role::Accent)];
    };
    let who = match by {
        Author::You => "you",
        other => other.label(),
    };
    out.push_str(&format!(" · edited by {who} "));
    let age = Span {
        face: Face::Named,
        ..Span::since(Since::Past(at), Role::Accent)
    };
    vec![Span::named(out, Role::Accent), age]
}

/// When the summary was written and from how many turns, what RESUME changed, then `undo`.
fn summed<'a>(plan: &Plan) -> Row<'a> {
    let Some(summary) = &plan.summary else {
        return Row::blank();
    };
    let mut said = summary
        .turns
        .map(|one| format!(" · from {one} turns"))
        .unwrap_or_default();
    let mut row = Row::blank();
    if let Some((ticked, added)) = plan.resumed() {
        said.push_str(&format!(" · plan ✓{ticked} +{added}"));
        row.end = vec![Span::thin("undo", Role::Muted).on(Target::Plan(Act::Undo))];
    }
    row.to(INSET)
        .push(Span::thin("summed up by the agent · ", Role::Ghost))
        .push(Span::since(Since::Past(summary.written_at), Role::Ghost))
        .push(Span::thin(said, Role::Ghost));
    row
}

/// `━━━━────`: the share of the steps done.
fn meter<'a>(plan: &Plan, cols: usize) -> Row<'a> {
    let cols = cols.saturating_sub(INSET);
    let done = ((plan::share(plan) * cols as f32).round() as usize).min(cols);
    let mut row = Row::blank();
    row.to(INSET);
    row.push(Span::thin("━".repeat(done), Role::Working));
    row.push(Span::thin("─".repeat(cols - done), Role::Ghost));
    row
}

/// `+ add a step`, or the field a new one is typed in.
fn add<'a>(planning: Option<&'a Planning>) -> Row<'a> {
    let mut row = Row::blank();
    row.to(INSET);
    match planning {
        Some(typing) => {
            row.push(Span::thin("+ ", Role::Faint));
            plan::typed(&mut row, typing, INSET + 2);
        }
        None => {
            row.push(Span::thin("+ add a step", Role::Ghost));
            row.target = Some(Target::Plan(Act::Add));
        }
    }
    row
}

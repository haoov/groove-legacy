//! The ask pane: what the cluster write or the pod command asks, then its change or its command.

use groove_controllers::AppState;
use groove_gfx::Rect;
use groove_types::{Approval, Ask};
use groove_ui_kit::base::style::Role;
use groove_ui_kit::layout::{Spec, stack};

use crate::Ui;
use crate::ctx::Ctx;
use crate::grid::paint::painted;
use crate::grid::{Row, Span};
use crate::hit::Target;

/// The tool whose ask runs a command in a pod.
const EXEC: &str = "kube_exec";
/// Cells a row's label takes before its value.
const LABEL: usize = 11;

/// The head row, then the command a pod runs, or the change a write makes once it is read.
pub fn draw(ctx: &mut Ctx, app: &AppState, ui: &Ui, body: Rect) {
    let Some(ask) = waiting(app) else {
        return;
    };
    let read = app.workspace.reviewed() == Some(ask.id.as_str());
    let rows = rows(app, &ask, read);
    let line = ctx.cell.height;
    let mut specs = vec![Spec::tall(line); rows.len()];
    specs.push(Spec::tall(line));
    let (lines, rest) = stack(body, &specs);
    for (rect, row) in lines.into_iter().zip(&rows) {
        painted(ctx, (rect, rect), row);
    }
    if read && ask.op != EXEC {
        super::diff::moded::body(ctx, app, ui, rest);
    }
}

/// The ask's rows over its change: its head, then the command's, or a word while it is read.
fn rows(app: &AppState, ask: &Ask, read: bool) -> Vec<Row<'static>> {
    let mut rows = vec![head(ask, read)];
    match approval(app) {
        Some(one) if one.op == EXEC => rows.extend(exec(one)),
        _ if !read => rows.push(Row::of(vec![Span::thin(
            "Reading the change…",
            Role::Faint,
        )])),
        _ => {}
    }
    rows
}

/// The cluster write the selected session waits on.
pub(crate) fn waiting(app: &AppState) -> Option<Ask> {
    let session = app.session.selected.as_ref()?;
    app.agent.asks(session).into_iter().next()
}

fn approval(app: &AppState) -> Option<&Approval> {
    let session = app.session.selected.as_ref()?;
    app.agent.reviewed(session)
}

/// What the write asks and what it acts on, then its answers once its change is `read`.
fn head(ask: &Ask, read: bool) -> Row<'static> {
    let asks = match ask.op.as_str() {
        groove_controllers::agent_service::tools::APPLY_EDIT => {
            groove_controllers::agent_service::tools::verb(&ask.op).to_uppercase()
        }
        op => crate::components::asks_to(op).to_uppercase(),
    };
    let mut row = Row::blank();
    row.push(Span::named(asks, Role::Attention))
        .push(Span::gap(2))
        .push(Span::thin(ask.subject.clone(), Role::Text));
    if read {
        let approve = Span::named("APPROVE", Role::Attention).on(Target::Approve(ask.id.clone()));
        let refuse = Span::thin("REFUSE", Role::Muted).on(Target::Refuse(ask.id.clone()));
        row.end = vec![approve.lit(), Span::gap(2), refuse.lit()];
    }
    row
}

/// The pod, its container and the command, and what the command is for when the agent said.
fn exec(asked: &Approval) -> Vec<Row<'static>> {
    let text = |name: &str| asked.payload[name].as_str().map(str::to_string);
    let container = text("container").unwrap_or_else(|| "default".into());
    let mut rows = vec![
        labelled("pod", text("target").unwrap_or_default()),
        labelled("container", container),
        labelled("command", text("shown").unwrap_or_default()),
    ];
    if let Some(reason) = text("reason").filter(|one| !one.trim().is_empty()) {
        let mut row = Row::blank();
        row.to(LABEL).push(Span::thin(reason, Role::Faint));
        rows.push(row);
    }
    rows
}

fn labelled(label: &'static str, value: String) -> Row<'static> {
    let mut row = Row::blank();
    row.push(Span::thin(label, Role::Muted));
    row.to(LABEL).push(Span::thin(value, Role::Text));
    row
}

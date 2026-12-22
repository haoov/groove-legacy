//! The card's rows: its head with the answers, then the command, or the question and its options.

use groove_types::chat::{Permission, Question};
use groove_ui_kit::base::style::Role;

use crate::grid::{Blocks, Field, Ground, Row, Span, key_of};
use crate::hit::{Answering, Target};
use crate::views::session::agent_pane::grid::wrap;

/// The cells an option's words start at, after its digit.
const INSET: usize = 3;

/// The card's rows, a block each.
pub(crate) struct Card {
    pub rows: Vec<Row<'static>>,
    pub revision: u64,
}

impl Blocks for Card {
    type Target = Target;

    fn count(&self) -> usize {
        self.rows.len()
    }

    fn lines(&self, at: usize) -> Vec<Row<'_>> {
        vec![self.rows[at].clone()]
    }

    fn size(&self, _at: usize) -> Option<usize> {
        Some(1)
    }

    fn key(&self, at: usize) -> u64 {
        key_of((self.revision, at))
    }

    fn revision(&self) -> u64 {
        self.revision
    }
}

/// The rows of `asked` on its question `picked`, `cols` wide; `place` names where it acts.
pub(crate) fn rows(
    asked: &Permission,
    picked: usize,
    place: &str,
    cols: usize,
) -> Vec<Row<'static>> {
    let id = asked.id.as_str();
    match asked.questions.get(picked) {
        Some(question) => {
            let of = format!("question {} of {}", picked + 1, asked.questions.len());
            let mut head = head(&of, &question.header);
            if picked > 0 {
                let back = Target::Answer(id.to_string(), Answering::Back);
                head.end.extend(pick("BACK", Role::Text, back));
            }
            let mut out = vec![head];
            out.extend(asking(question, id, cols));
            out
        }
        None => {
            let title = format!("{} asks leave", named(&asked.tool));
            let mut out = vec![answered(head(&title, place), id)];
            let detail = asked.detail.as_deref().unwrap_or_default();
            out.extend(
                wrap(detail, cols.saturating_sub(2))
                    .into_iter()
                    .map(|line| {
                        let mut row = Row::of(vec![Span::thin(line, Role::Text)]);
                        (row.ground, row.inset) = (Ground::Code, 1);
                        row
                    }),
            );
            out
        }
    }
}

/// The rows of the command at most, under the head.
pub(crate) fn tall(asked: &Permission, picked: usize, rows: usize) -> usize {
    match asked.questions.get(picked) {
        Some(_) => rows,
        None => rows.min(1 + groove_ui_kit::base::tokens::DETAIL_LINES),
    }
}

/// The head on the attention tint: what it asks in capitals, then where, faint.
fn head(title: &str, place: &str) -> Row<'static> {
    let mut row = Row::of(vec![
        Span::named(title.to_uppercase(), Role::Attention),
        Span::gap(2),
        Span::thin(place.to_string(), Role::Ghost),
    ]);
    row.ground = Ground::Tint(Role::Attention);
    row
}

/// `ALLOW ENTER  REFUSE ESC` at the head's end.
fn answered(mut row: Row<'static>, id: &str) -> Row<'static> {
    let allow = Target::Answer(id.to_string(), Answering::Allow);
    let refuse = Target::Answer(id.to_string(), Answering::Refuse);
    row.end.extend(pick("ALLOW", Role::Attention, allow));
    row.end
        .extend([Span::gap(1), Span::thin("ENTER", Role::Ghost), Span::gap(2)]);
    row.end.extend(pick("REFUSE", Role::Text, refuse));
    row.end
        .extend([Span::gap(1), Span::thin("ESC", Role::Ghost)]);
    row
}

fn pick(shown: &str, role: Role, target: Target) -> Vec<Span<'static>> {
    let shown = shown.to_string();
    Field::Pick {
        shown,
        role,
        target,
    }
    .spans()
}

/// The question, each option on its digit over what it means, then how to answer.
fn asking(question: &Question, id: &str, cols: usize) -> Vec<Row<'static>> {
    let mut out: Vec<Row<'static>> = wrap(&question.question, cols)
        .into_iter()
        .map(|line| Row::of(vec![Span::named(line, Role::Text)]))
        .collect();
    out.push(Row::blank());
    for (at, option) in question.options.iter().enumerate() {
        let about = question.described.get(at).map_or("", String::as_str);
        out.extend(choice((at, option), about, id, cols));
    }
    out.push(Row::blank());
    out.push(Row::of(vec![Span::thin("A digit picks.", Role::Faint)]));
    out
}

/// One option: its digit and words, then what it means, faint, the rows after the first joined.
fn choice((at, option): (usize, &str), about: &str, id: &str, cols: usize) -> Vec<Row<'static>> {
    let target = Target::Answer(id.to_string(), Answering::Pick(option.to_string()));
    let room = cols.saturating_sub(INSET);
    let said = wrap(option, room).into_iter().map(|one| (one, Role::Text));
    let meant = wrap(about, room).into_iter().map(|one| (one, Role::Faint));
    let mut out = Vec::new();
    for (n, (text, role)) in said.chain(meant).enumerate() {
        let mut row = Row::blank();
        if n == 0 {
            row.push(Span::thin((at + 1).to_string(), Role::Muted));
        }
        row.to(INSET).push(Span::thin(text, role));
        (row.target, row.joined) = (Some(target.clone()), n > 0);
        out.push(row);
    }
    out
}

/// An MCP tool by its server and its own name.
fn named(tool: &str) -> String {
    match tool.strip_prefix("mcp__") {
        Some(rest) => rest.replacen("__", " · ", 1).replace('_', " "),
        None => tool.to_string(),
    }
}
